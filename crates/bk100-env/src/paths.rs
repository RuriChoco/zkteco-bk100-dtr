//! OS-native local backup storage paths so .bak files never clutter the USB flash drive.

use std::path::{Path, PathBuf};

const APP_DIR_NAME: &str = "bk100-dpwh-rix";

fn local_app_data_opt() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(app_data) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(app_data).join(APP_DIR_NAME));
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join(APP_DIR_NAME));
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return Some(
                PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join(APP_DIR_NAME),
            );
        }
    }

    None
}

/// Return the local PC application data directory.
pub fn local_app_data_dir() -> PathBuf {
    local_app_data_opt().unwrap_or_else(|| PathBuf::from("."))
}

/// Return the local PC directory where automatic pre-overwrite user.dat backups are stored.
pub fn local_backup_dir() -> PathBuf {
    local_app_data_opt()
        .map(|dir| dir.join("backups"))
        .unwrap_or_else(|| PathBuf::from("backups"))
}

/// Return the drive-UUID-prefixed local legal names CSV path inside `base_dir` for `folder`.
pub fn local_legal_names_path_in(base_dir: &Path, folder: &Path) -> PathBuf {
    base_dir.join(format!(
        "{}_legal_names.csv",
        crate::filesystem::volume_uuid_prefix(folder)
    ))
}

/// Return the local PC drive-UUID-prefixed CSV file storing employee Full Legal Names for `folder`.
pub fn local_legal_names_path_for_folder(folder: &Path) -> PathBuf {
    local_legal_names_path_in(&local_app_data_dir(), folder)
}
