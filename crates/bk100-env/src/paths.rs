//! OS-native local backup storage paths so .bak files never clutter the USB flash drive.

use std::path::PathBuf;

const APP_DIR_NAME: &str = "bk100-dpwh-rix";

/// Return the local PC directory where automatic pre-overwrite user.dat backups are stored.
pub fn local_backup_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            return PathBuf::from(app_data).join(APP_DIR_NAME).join("backups");
        }
    }

    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg).join(APP_DIR_NAME).join("backups");
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_DIR_NAME)
                .join("backups");
        }
    }

    PathBuf::from("backups")
}
