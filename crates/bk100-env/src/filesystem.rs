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

/// Strip Windows extended-length verbatim prefixes (`\\?\` and `\\?\UNC\`) for friendly display.
pub fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{unc}"));
    }
    if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        return PathBuf::from(stripped);
    }
    path.to_path_buf()
}

/// Canonicalize `path` when possible and remove Windows `\\?\` prefixes for display and matching.
pub fn clean_display_path(path: &Path) -> PathBuf {
    let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    strip_windows_verbatim_prefix(&canon)
}

/// Return the USB drive root if `path` is a nested subfolder inside a detected removable drive.
/// The BK100 Pro ignores files inside subfolders and reads only the USB root directory.
pub fn is_subfolder_of_usb_drive(path: &Path, drives: &[UsbDrive]) -> Option<PathBuf> {
    let canon_target = clean_display_path(path);
    for drive in drives {
        let canon_root = clean_display_path(&drive.path);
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

fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

fn sanitize_uuid_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

#[cfg(target_os = "linux")]
fn find_linux_volume_uuid(canon_dir: &Path) -> Option<(PathBuf, String)> {
    let mounts = fs::read_to_string("/proc/mounts").ok()?;
    let mut best_match: Option<(usize, PathBuf, String)> = None;

    for line in mounts.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let mount_path = PathBuf::from(decode_mount_escapes(parts[1]));
        if !canon_dir.starts_with(&mount_path) {
            continue;
        }
        let depth = mount_path.as_os_str().len();
        if best_match
            .as_ref()
            .is_none_or(|(best_depth, _, _)| depth > *best_depth)
        {
            best_match = Some((depth, mount_path, parts[0].to_string()));
        }
    }

    let (_, mount_path, dev_spec) = best_match?;
    let canon_dev = fs::canonicalize(&dev_spec).ok()?;
    let entries = fs::read_dir("/dev/disk/by-uuid").ok()?;
    for entry in entries.flatten() {
        let link_path = entry.path();
        if let Ok(target) = fs::canonicalize(&link_path) {
            if target == canon_dev {
                let raw_uuid = entry.file_name().to_string_lossy().to_string();
                let clean = sanitize_uuid_token(&raw_uuid);
                if !clean.is_empty() {
                    return Some((mount_path, clean));
                }
            }
        }
    }
    None
}

/// Return a filename-safe drive UUID prefix for `dir` so local caches stay isolated per drive.
pub fn volume_uuid_prefix(dir: &Path) -> String {
    let canon_dir = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());

    #[cfg(target_os = "linux")]
    {
        if let Some((mount_path, uuid)) = find_linux_volume_uuid(&canon_dir) {
            if canon_dir == mount_path {
                return uuid;
            }
            if let Ok(rel) = canon_dir.strip_prefix(&mount_path) {
                let rel_str = rel.to_string_lossy();
                if !rel_str.is_empty() {
                    return format!("{uuid}-{}", fnv1a_64_hex(rel_str.as_bytes()));
                }
            }
            return uuid;
        }
        return format!("vol-{}", fnv1a_64_hex(canon_dir.to_string_lossy().as_bytes()));
    }

    #[cfg(windows)]
    {
        let raw = canon_dir.to_string_lossy();
        let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
        let bytes = stripped.as_bytes();
        if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
            let root_str = format!("{}:\\", (bytes[0] as char).to_ascii_uppercase());
            let wide_root: Vec<u16> = root_str.encode_utf16().chain(std::iter::once(0)).collect();
            let mut serial: u32 = 0;
            let ok = unsafe {
                win_api::GetVolumeInformationW(
                    wide_root.as_ptr(),
                    std::ptr::null_mut(),
                    0,
                    &mut serial,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    0,
                )
            };
            if ok != 0 && serial != 0 {
                let uuid = sanitize_uuid_token(&format!("{:04X}-{:04X}", serial >> 16, serial & 0xFFFF));
                let rel = &stripped[3..];
                if rel.is_empty() {
                    return uuid;
                }
                return format!("{uuid}-{}", fnv1a_64_hex(rel.to_ascii_lowercase().as_bytes()));
            }
        }
        return format!("vol-{}", fnv1a_64_hex(stripped.to_ascii_lowercase().as_bytes()));
    }

    #[cfg(not(any(target_os = "linux", windows)))]
    {
        format!("vol-{}", fnv1a_64_hex(canon_dir.to_string_lossy().as_bytes()))
    }
}
