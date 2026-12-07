//! Removable USB drive detection, FAT32 validation, and case-insensitive file lookup.

use std::fs;
use std::path::{Path, PathBuf};

/// Metadata about a mounted removable drive candidate for BK100 Pro USB transfers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDrive {
    pub path: PathBuf,
    pub label: String,
    pub fs_type: String,
    pub is_fat32: bool,
    pub has_user_dat: bool,
}

/// Find a file in `dir` matching `filename` case-insensitively while preserving on-disk casing.
pub fn find_file_case_insensitive(dir: &Path, filename: &str) -> Option<PathBuf> {
    if let Ok(entries) = fs::read_dir(dir) {
        let mut fallback: Option<PathBuf> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name == filename {
                    return Some(path);
                }
                if fallback.is_none() && name.eq_ignore_ascii_case(filename) {
                    fallback = Some(path);
                }
            }
        }
        return fallback;
    }

    let exact = dir.join(filename);
    if exact.is_file() {
        return Some(exact);
    }
    None
}

/// Find ZKTeco attendance log files (e.g. attlog.dat, 1_attlog.dat, ATTLOG.DAT) in `dir`.
pub fn find_attlog_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut matches: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                return false;
            };
            let lower = name.to_ascii_lowercase();
            lower.contains("attlog") && (lower.ends_with(".dat") || lower.ends_with(".txt"))
        })
        .collect();
    matches.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    matches
}

/// Return the USB drive root if `path` is a nested subfolder inside a detected removable drive.
/// The BK100 Pro ignores files inside subfolders and reads only the USB root directory.
pub fn is_subfolder_of_usb_drive(path: &Path, drives: &[UsbDrive]) -> Option<PathBuf> {
    let canon_target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    for drive in drives {
        let canon_root = fs::canonicalize(&drive.path).unwrap_or_else(|_| drive.path.clone());
        if canon_target != canon_root && canon_target.starts_with(&canon_root) {
            return Some(drive.path.clone());
        }
    }
    None
}

/// Detect mounted removable USB drives on Linux or Windows.
pub fn detect_usb_drives() -> Vec<UsbDrive> {
    detect_usb_drives_platform()
}

#[cfg(target_os = "linux")]
fn decode_mount_escapes(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let oct = &raw[i + 1..i + 4];
            if oct.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
                if let Ok(val) = u8::from_str_radix(oct, 8) {
                    out.push(val as char);
                    i += 4;
                    continue;
                }
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

#[cfg(target_os = "linux")]
fn detect_usb_drives_platform() -> Vec<UsbDrive> {
    let Ok(contents) = fs::read_to_string("/proc/mounts") else {
        return Vec::new();
    };
    let mut drives = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    for line in contents.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let mount_point = decode_mount_escapes(parts[1]);
        let fs_type = parts[2].to_ascii_lowercase();

        if mount_point.starts_with("/boot") {
            continue;
        }

        let is_removable_mount = mount_point.starts_with("/run/media/")
            || mount_point.starts_with("/media/")
            || mount_point.starts_with("/mnt/");
        let is_fat_fs = matches!(fs_type.as_str(), "vfat" | "fat32" | "msdos");

        if !is_removable_mount && !is_fat_fs {
            continue;
        }

        let path = PathBuf::from(&mount_point);
        if !path.is_dir() || !seen_paths.insert(path.clone()) {
            continue;
        }

        let label = path
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("USB Drive")
            .to_string();

        let has_user_dat = find_file_case_insensitive(&path, "user.dat").is_some();
        drives.push(UsbDrive {
            path,
            label,
            fs_type,
            is_fat32: is_fat_fs,
            has_user_dat,
        });
    }

    drives
}

#[cfg(windows)]
mod win_api {
    pub const DRIVE_REMOVABLE: u32 = 2;

    extern "system" {
        pub fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
        pub fn GetVolumeInformationW(
            lpRootPathName: *const u16,
            lpVolumeNameBuffer: *mut u16,
            nVolumeNameSize: u32,
            lpVolumeSerialNumber: *mut u32,
            lpMaximumComponentLength: *mut u32,
            lpFileSystemFlags: *mut u32,
            lpFileSystemNameBuffer: *mut u16,
            nFileSystemNameSize: u32,
        ) -> i32;
    }
}

#[cfg(windows)]
fn utf16_z_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

#[cfg(windows)]
fn detect_usb_drives_platform() -> Vec<UsbDrive> {
    let mut drives = Vec::new();
    for letter in b'D'..=b'Z' {
        let root_str = format!("{}:\\", letter as char);
        let wide_root: Vec<u16> = root_str.encode_utf16().chain(std::iter::once(0)).collect();
        let drive_type = unsafe { win_api::GetDriveTypeW(wide_root.as_ptr()) };
        if drive_type != win_api::DRIVE_REMOVABLE {
            continue;
        }

        let mut vol_name = [0u16; 261];
        let mut fs_name = [0u16; 64];
        let ok = unsafe {
            win_api::GetVolumeInformationW(
                wide_root.as_ptr(),
                vol_name.as_mut_ptr(),
                vol_name.len() as u32,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                fs_name.as_mut_ptr(),
                fs_name.len() as u32,
            )
        };

        let (label, fs_type) = if ok != 0 {
            let lbl = utf16_z_to_string(&vol_name);
            let fs = utf16_z_to_string(&fs_name);
            (
                if lbl.is_empty() {
                    format!("USB Drive ({}:)", letter as char)
                } else {
                    format!("{} ({}:)", lbl, letter as char)
                },
                fs,
            )
        } else {
            (format!("USB Drive ({}:)", letter as char), String::from("Unknown"))
        };

        let path = PathBuf::from(&root_str);
        let is_fat32 = matches!(
            fs_type.to_ascii_uppercase().as_str(),
            "FAT32" | "FAT" | "FAT16"
        );
        let has_user_dat = find_file_case_insensitive(&path, "user.dat").is_some();

        drives.push(UsbDrive {
            path,
            label,
            fs_type,
            is_fat32,
            has_user_dat,
        });
    }
    drives
}

#[cfg(not(any(target_os = "linux", windows)))]
fn detect_usb_drives_platform() -> Vec<UsbDrive> {
    Vec::new()
}
