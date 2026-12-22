//! Cross-platform environment preflight checks (encoding, filesystem, permissions, backup paths).

pub mod encoding;
pub mod filesystem;
pub mod paths;
pub mod permissions;

use std::fs;
use std::path::Path;

use filesystem::{clean_display_path, detect_usb_drives, is_subfolder_of_usb_drive};
use paths::local_backup_dir;
use permissions::{check_dir_readable, check_dir_writable_and_atomic, EnvSeverity, PreflightCheck};

/// Aggregated preflight report for a target USB or workspace directory.
#[derive(Debug, Clone)]
pub struct EnvPreflightReport {
    pub checks: Vec<PreflightCheck>,
    pub has_errors: bool,
}

/// Run readability, writability, FAT32, USB-root, and local backup checks for `dir`.
pub fn run_folder_preflight(dir: &Path) -> EnvPreflightReport {
    let mut checks = Vec::new();

    let read_check = check_dir_readable(dir);
    let readable = read_check.severity != EnvSeverity::Error;
    checks.push(read_check);

    if readable {
        checks.push(check_dir_writable_and_atomic(dir));
    }

    let drives = detect_usb_drives();
    let canon_dir = clean_display_path(dir);

    if let Some(drive) = drives.iter().find(|d| clean_display_path(&d.path) == canon_dir) {
        if drive.is_fat32 {
            checks.push(PreflightCheck {
                severity: EnvSeverity::Pass,
                code: "USB_FAT32_OK".to_string(),
                message: format!("USB drive '{}' uses {} (compatible with BK100 Pro).", drive.label, drive.fs_type),
            });
        } else {
            checks.push(PreflightCheck {
                severity: EnvSeverity::Warning,
                code: "USB_NOT_FAT32".to_string(),
                message: format!(
                    "USB drive '{}' uses {} instead of FAT32. The BK100 Pro may ignore non-FAT32 drives.",
                    drive.label, drive.fs_type
                ),
            });
        }
    } else if let Some(usb_root) = is_subfolder_of_usb_drive(dir, &drives) {
        checks.push(PreflightCheck {
            severity: EnvSeverity::Warning,
            code: "USB_SUBFOLDER_WARNING".to_string(),
            message: format!(
                "Selected folder is inside a subfolder of '{}'. The BK100 Pro only reads user.dat from the USB root.",
                usb_root.display()
            ),
        });
    }

    let backup_dir = local_backup_dir();
    if let Err(err) = fs::create_dir_all(&backup_dir) {
        checks.push(PreflightCheck {
            severity: EnvSeverity::Warning,
            code: "BACKUP_DIR_CREATE_FAILED".to_string(),
            message: format!(
                "Could not create local PC backup folder '{}': {err}.",
                backup_dir.display()
            ),
        });
    } else {
        let bk_probe = check_dir_writable_and_atomic(&backup_dir);
        if bk_probe.severity == EnvSeverity::Error {
            checks.push(PreflightCheck {
                severity: EnvSeverity::Warning,
                code: "BACKUP_DIR_NOT_WRITABLE".to_string(),
                message: format!(
                    "Local PC backup folder '{}' is not writable: {}",
                    backup_dir.display(),
                    bk_probe.message
                ),
            });
        } else {
            checks.push(PreflightCheck {
                severity: EnvSeverity::Pass,
                code: "BACKUP_DIR_OK".to_string(),
                message: format!("Local PC backups save to '{}'.", backup_dir.display()),
            });
        }
    }

    let has_errors = checks.iter().any(|c| c.severity == EnvSeverity::Error);
    EnvPreflightReport { checks, has_errors }
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding::{check_device_text, decode_text_lossy, normalize_line_endings, strip_utf8_bom};
    use filesystem::find_file_case_insensitive;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEMP_SEQ: AtomicUsize = AtomicUsize::new(1);

    fn make_temp_dir(label: &str) -> PathBuf {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "bk100_env_test_{}_{}_{}",
            label,
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn bom_and_line_endings_and_latin1_fallback() {
        assert_eq!(strip_utf8_bom("\u{FEFF}employee_id,name"), "employee_id,name");
        assert_eq!(normalize_line_endings("a\r\nb\rc\n"), "a\nb\nc\n");

        let utf8_bom = b"\xEF\xBB\xBF1001,Juan\r\n";
        let (decoded, fallback) = decode_text_lossy(utf8_bom);
        assert!(!fallback);
        assert_eq!(decoded, "1001,Juan\r\n");

        let latin1 = b"1002,Pe\xf1a";
        let (decoded_l1, fallback_l1) = decode_text_lossy(latin1);
        assert!(fallback_l1);
        assert_eq!(decoded_l1, "1002,Peña");

        let chk = check_device_text("Name", "Juan Dela Cruz", 23);
        assert!(!chk.exceeds_limit);
        assert!(chk.is_ascii);
        assert_eq!(chk.byte_len, 14);
    }

    #[test]
    fn case_insensitive_lookup_and_writable_probe() {
        let dir = make_temp_dir("lookup");
        let upper = dir.join("USER.DAT");
        fs::write(&upper, b"test").expect("write USER.DAT");

        let found = find_file_case_insensitive(&dir, "user.dat");
        assert_eq!(found.as_deref(), Some(upper.as_path()));

        assert_eq!(check_dir_readable(&dir).severity, EnvSeverity::Pass);
        assert_eq!(check_dir_writable_and_atomic(&dir).severity, EnvSeverity::Pass);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_attlog_files_discovers_variants_and_ignores_user_dat() {
        let dir = make_temp_dir("attlog_scan");
        fs::write(dir.join("user.dat"), b"u").expect("write user.dat");
        fs::write(dir.join("1_attlog.dat"), b"a").expect("write 1_attlog.dat");
        fs::write(dir.join("ATTLOG.DAT"), b"b").expect("write ATTLOG.DAT");
        fs::write(dir.join("notes.txt"), b"c").expect("write notes.txt");

        let found = filesystem::find_attlog_files(&dir);
        let names: Vec<String> = found
            .iter()
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
            .collect();
        assert_eq!(names, vec!["1_attlog.dat".to_string(), "ATTLOG.DAT".to_string()]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn readonly_directory_detected_gracefully() {
        use std::os::unix::fs::PermissionsExt;

        // Root ignores POSIX mode 0555 directory write restrictions.
        if fs::read_to_string("/proc/self/status")
            .map(|s| s.contains("Uid:\t0\t"))
            .unwrap_or(false)
        {
            return;
        }

        let dir = make_temp_dir("readonly");
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).expect("chmod 0555");

        let probe = check_dir_writable_and_atomic(&dir);
        assert_eq!(probe.severity, EnvSeverity::Error);
        assert_eq!(probe.code, "DIR_NOT_WRITABLE");

        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).expect("restore 0755");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn volume_uuid_prefix_is_stable_safe_and_distinct_per_folder() {
        let root = make_temp_dir("uuid_prefix");
        let usb_a = root.join("usb_a");
        let usb_b = root.join("usb_b");
        fs::create_dir_all(&usb_a).expect("create usb_a");
        fs::create_dir_all(&usb_b).expect("create usb_b");

        let prefix_a1 = filesystem::volume_uuid_prefix(&usb_a);
        let prefix_a2 = filesystem::volume_uuid_prefix(&usb_a);
        let prefix_b = filesystem::volume_uuid_prefix(&usb_b);

        assert!(!prefix_a1.is_empty());
        assert_eq!(prefix_a1, prefix_a2);
        assert_ne!(prefix_a1, prefix_b);
        assert!(prefix_a1
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert!(prefix_b
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn strip_windows_verbatim_prefix_formats_friendly_paths() {
        use filesystem::strip_windows_verbatim_prefix;

        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"\\?\E:\")),
            PathBuf::from(r"E:\")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"\\?\C:\Users\Staff\DTR")),
            PathBuf::from(r"C:\Users\Staff\DTR")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new(r"\\?\UNC\server\share\dtr")),
            PathBuf::from(r"\\server\share\dtr")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(Path::new("/run/media/usb")),
            PathBuf::from("/run/media/usb")
        );
    }
}
