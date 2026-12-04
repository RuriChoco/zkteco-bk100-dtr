//! Directory readability, writability, and atomic-rename preflight probes.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Outcome severity for environment preflight checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvSeverity {
    Pass,
    Warning,
    Error,
}

/// Single preflight finding with a stable code and plain-English operator guidance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightCheck {
    pub severity: EnvSeverity,
    pub code: String,
    pub message: String,
}

/// Verify that `dir` exists and can be listed by the current user.
pub fn check_dir_readable(dir: &Path) -> PreflightCheck {
    if !dir.exists() {
        return PreflightCheck {
            severity: EnvSeverity::Error,
            code: "DIR_NOT_FOUND".to_string(),
            message: format!(
                "Folder '{}' does not exist. Plug in the USB drive or choose another folder.",
                dir.display()
            ),
        };
    }
    if !dir.is_dir() {
        return PreflightCheck {
            severity: EnvSeverity::Error,
            code: "NOT_A_DIRECTORY".to_string(),
            message: format!(
                "'{}' is a file, not a folder. Select the USB drive root folder.",
                dir.display()
            ),
        };
    }
    match fs::read_dir(dir) {
        Ok(_) => PreflightCheck {
            severity: EnvSeverity::Pass,
            code: "DIR_READABLE".to_string(),
            message: format!("Folder '{}' is readable.", dir.display()),
        },
        Err(err) => PreflightCheck {
            severity: EnvSeverity::Error,
            code: "DIR_UNREADABLE".to_string(),
            message: map_io_error("read folder", dir, &err),
        },
    }
}

/// Probe write and atomic-rename capability in `dir` without leaving probe files behind.
pub fn check_dir_writable_and_atomic(dir: &Path) -> PreflightCheck {
    if !dir.is_dir() {
        return PreflightCheck {
            severity: EnvSeverity::Error,
            code: "DIR_NOT_WRITABLE".to_string(),
            message: format!(
                "Cannot write to '{}' because the folder is missing or unplugged.",
                dir.display()
            ),
        };
    }

    let pid = std::process::id();
    let probe_a = dir.join(format!(".bk100_probe_{pid}"));
    let probe_b = dir.join(format!(".bk100_probe_{pid}.tmp"));

    let _ = fs::remove_file(&probe_a);
    let _ = fs::remove_file(&probe_b);

    if let Err(err) = fs::write(&probe_a, b"") {
        return PreflightCheck {
            severity: EnvSeverity::Error,
            code: "DIR_NOT_WRITABLE".to_string(),
            message: map_io_error("write to", dir, &err),
        };
    }

    if let Err(err) = fs::rename(&probe_a, &probe_b) {
        let _ = fs::remove_file(&probe_a);
        return PreflightCheck {
            severity: EnvSeverity::Error,
            code: "ATOMIC_RENAME_FAILED".to_string(),
            message: map_io_error("rename files in", dir, &err),
        };
    }

    let _ = fs::remove_file(&probe_b);
    PreflightCheck {
        severity: EnvSeverity::Pass,
        code: "DIR_WRITABLE".to_string(),
        message: format!("Folder '{}' allows safe saving.", dir.display()),
    }
}

fn map_io_error(action: &str, dir: &Path, err: &std::io::Error) -> String {
    match err.kind() {
        ErrorKind::PermissionDenied => format!(
            "Permission denied trying to {action} '{}'. Check write permissions or unlock the drive.",
            dir.display()
        ),
        ErrorKind::ReadOnlyFilesystem => format!(
            "'{}' is mounted read-only. Flip the physical write-protect switch or remount read-write.",
            dir.display()
        ),
        _ => format!(
            "Could not {action} '{}': {err}. Check that the USB drive is connected and not in use by another program.",
            dir.display()
        ),
    }
}
