//! Exact 72-byte ZKTeco BK100 Pro user.dat parser, serializer, and safe atomic writer.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use bk100_env::filesystem::find_file_case_insensitive;
use bk100_env::permissions::{check_dir_writable_and_atomic, EnvSeverity};
use chrono::Local;

use crate::CoreError;

pub const USER_RECORD_SIZE: usize = 72;
pub const MAX_UID: u16 = u16::MAX;
pub const MAX_NAME_BYTES: usize = 23;
pub const MAX_PASSWORD_BYTES: usize = 8;
pub const MAX_PIN2_BYTES: usize = 23;
pub const BK100_RECOMMENDED_PIN2_DIGITS: usize = 9;
pub const PRIVILEGE_EMPLOYEE: u8 = 0;
pub const PRIVILEGE_SUPER_ADMIN: u8 = 14;

/// Decoded 72-byte ZKTeco BK100 Pro user record (<HB8s24sIB8s24s).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserRecord {
    pub uid: u16,
    pub privilege: u8,
    pub password: String,
    pub name: String,
    pub card: u32,
    pub group: u8,
    pub timezones: [u16; 4],
    pub user_id: String,
}

/// Result of a safe atomic write of user.dat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteReport {
    pub target_path: PathBuf,
    pub backup_path: Option<PathBuf>,
    pub record_count: usize,
    pub byte_len: usize,
}

/// Plain-language role label for BK100 Pro privilege codes (User Mode = 0, Super Admin = 14).
pub fn role_label(privilege: u8) -> String {
    match privilege {
        PRIVILEGE_EMPLOYEE => "Employee".to_string(),
        PRIVILEGE_SUPER_ADMIN => "Super Admin".to_string(),
        other => format!("Other ({other})"),
    }
}

/// Returns true when `privilege` matches one of the two hardware-supported BK100 Pro modes.
pub fn is_supported_privilege(privilege: u8) -> bool {
    matches!(privilege, PRIVILEGE_EMPLOYEE | PRIVILEGE_SUPER_ADMIN)
}

pub(crate) fn decode_cstr(raw: &[u8]) -> String {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let slice = &raw[..end];
    match std::str::from_utf8(slice) {
        Ok(s) => s.to_string(),
        Err(_) => slice.iter().map(|&b| b as char).collect(),
    }
}

fn encode_fixed(
    value: &str,
    buf: &mut [u8],
    field_name: &str,
    require_nul: bool,
) -> Result<(), CoreError> {
    let bytes = value.as_bytes();
    let max_len = if require_nul { buf.len() - 1 } else { buf.len() };
    if bytes.len() > max_len {
        return Err(CoreError::Validation(format!(
            "{field_name} is {} bytes, maximum allowed is {max_len} bytes.",
            bytes.len()
        )));
    }
    buf.fill(0);
    buf[..bytes.len()].copy_from_slice(bytes);
    Ok(())
}

impl UserRecord {
    /// Decode one exact 72-byte record from user.dat.
    pub fn from_bytes(raw: &[u8]) -> Result<Self, CoreError> {
        if raw.len() != USER_RECORD_SIZE {
            return Err(CoreError::BinaryFormat(format!(
                "Expected {USER_RECORD_SIZE}-byte user record, got {} bytes.",
                raw.len()
            )));
        }

        let uid = u16::from_le_bytes([raw[0], raw[1]]);
        let privilege = raw[2];
        let password = decode_cstr(&raw[3..11]);
        let name = decode_cstr(&raw[11..35]);
        let card = u32::from_le_bytes([raw[35], raw[36], raw[37], raw[38]]);
        let group = raw[39];
        let timezones = [
            u16::from_le_bytes([raw[40], raw[41]]),
            u16::from_le_bytes([raw[42], raw[43]]),
            u16::from_le_bytes([raw[44], raw[45]]),
            u16::from_le_bytes([raw[46], raw[47]]),
        ];
        let user_id = decode_cstr(&raw[48..72]);

        Ok(Self {
            uid,
            privilege,
            password,
            name,
            card,
            group,
            timezones,
            user_id,
        })
    }

    /// Encode this user into the exact 72-byte hardware-verified layout.
    pub fn to_bytes(&self) -> Result<[u8; USER_RECORD_SIZE], CoreError> {
        if self.uid == 0 {
            return Err(CoreError::Validation(
                "Internal UID must be between 1 and 65535.".to_string(),
            ));
        }

        let mut out = [0u8; USER_RECORD_SIZE];
        out[0..2].copy_from_slice(&self.uid.to_le_bytes());
        out[2] = self.privilege;

        // Hardware allows full 8-digit passcodes with no trailing NUL inside the 8-byte slot.
        encode_fixed(&self.password, &mut out[3..11], "Passcode", false)?;
        encode_fixed(&self.name, &mut out[11..35], "Employee Name", true)?;
        out[35..39].copy_from_slice(&self.card.to_le_bytes());
        out[39] = self.group;

        for (i, tz) in self.timezones.iter().enumerate() {
            let start = 40 + i * 2;
            out[start..start + 2].copy_from_slice(&tz.to_le_bytes());
        }

        encode_fixed(&self.user_id, &mut out[48..72], "Employee ID", true)?;
        Ok(out)
    }
}

/// Parse user.dat from disk, surfacing trailing partial-byte warnings without crashing.
pub fn parse_user_dat(path: &Path) -> Result<(Vec<UserRecord>, Vec<String>), CoreError> {
    let raw = fs::read(path).map_err(|e| {
        CoreError::Io(format!(
            "Could not read '{}': {e}. Check that the USB drive is still connected.",
            path.display()
        ))
    })?;

    let mut warnings = Vec::new();
    let remainder = raw.len() % USER_RECORD_SIZE;
    if remainder != 0 {
        warnings.push(format!(
            "user.dat size ({} B) is not a multiple of {USER_RECORD_SIZE} B; ignoring trailing {remainder} B.",
            raw.len()
        ));
    }

    let count = raw.len() / USER_RECORD_SIZE;
    let mut users = Vec::with_capacity(count);
    for idx in 0..count {
        let start = idx * USER_RECORD_SIZE;
        users.push(UserRecord::from_bytes(&raw[start..start + USER_RECORD_SIZE])?);
    }

    Ok((users, warnings))
}

/// Serialize all user records into contiguous 72-byte blocks.
pub fn serialize_user_dat(users: &[UserRecord]) -> Result<Vec<u8>, CoreError> {
    let mut out = Vec::with_capacity(users.len() * USER_RECORD_SIZE);
    for user in users {
        out.extend_from_slice(&user.to_bytes()?);
    }
    Ok(out)
}

/// Write user.dat directly to `target_dir/user.dat` with local PC backup and read-back verification.
pub fn write_user_dat_safe(
    users: &[UserRecord],
    target_dir: &Path,
    backup_dir: &Path,
) -> Result<WriteReport, CoreError> {
    let probe = check_dir_writable_and_atomic(target_dir);
    if probe.severity == EnvSeverity::Error {
        return Err(CoreError::Io(probe.message));
    }

    let payload = serialize_user_dat(users)?;
    let existing_usb_file = find_file_case_insensitive(target_dir, "user.dat");

    // Store pre-overwrite backups locally on the PC so .bak files never pollute the USB root.
    let mut backup_path = None;
    if let Some(existing) = &existing_usb_file {
        fs::create_dir_all(backup_dir).map_err(|e| {
            CoreError::Io(format!(
                "Could not create local backup folder '{}': {e}.",
                backup_dir.display()
            ))
        })?;
        let stamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let mut candidate = backup_dir.join(format!("user.dat.bak.{stamp}"));
        let mut seq = 1usize;
        while candidate.exists() {
            candidate = backup_dir.join(format!("user.dat.bak.{stamp}_{seq}"));
            seq += 1;
        }
        fs::copy(existing, &candidate).map_err(|e| {
            CoreError::Io(format!(
                "Could not back up existing user.dat to '{}': {e}.",
                candidate.display()
            ))
        })?;
        backup_path = Some(candidate);
    }

    let target_path = target_dir.join("user.dat");
    let tmp_path = target_dir.join(format!(".user.dat.{}.tmp", std::process::id()));
    {
        let mut file = File::create(&tmp_path).map_err(|e| {
            CoreError::Io(format!(
                "Could not create temporary file in '{}': {e}.",
                target_dir.display()
            ))
        })?;
        file.write_all(&payload).map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            CoreError::Io(format!("Failed writing temporary user.dat: {e}."))
        })?;
        file.sync_all().map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            CoreError::Io(format!("Failed flushing user.dat to disk: {e}."))
        })?;
    }

    fs::rename(&tmp_path, &target_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        CoreError::Io(format!(
            "Could not replace '{}': {e}.",
            target_path.display()
        ))
    })?;

    // Remove stale differently-cased USER.DAT on case-sensitive filesystems after backup + rename.
    if let Some(existing) = &existing_usb_file {
        if existing != &target_path && existing.exists() {
            let same_file = fs::canonicalize(existing).ok() == fs::canonicalize(&target_path).ok();
            if !same_file {
                let _ = fs::remove_file(existing);
            }
        }
    }

    let written_bytes = fs::read(&target_path).map_err(|e| {
        CoreError::Io(format!(
            "Saved '{}' but could not read it back to verify: {e}.",
            target_path.display()
        ))
    })?;
    if written_bytes.len() != users.len() * USER_RECORD_SIZE || written_bytes != payload {
        return Err(CoreError::BinaryFormat(format!(
            "Read-back verification failed for '{}': expected {} bytes, read {} bytes.",
            target_path.display(),
            payload.len(),
            written_bytes.len()
        )));
    }

    let (re_parsed, warns) = parse_user_dat(&target_path)?;
    if !warns.is_empty() || re_parsed.len() != users.len() {
        return Err(CoreError::BinaryFormat(format!(
            "Re-parse verification failed for '{}': expected {} users, parsed {}.",
            target_path.display(),
            users.len(),
            re_parsed.len()
        )));
    }

    Ok(WriteReport {
        target_path,
        backup_path,
        record_count: users.len(),
        byte_len: payload.len(),
    })
}

/// Format a byte buffer as a 16-byte-per-line hex + ASCII dump for IT inspection.
pub fn format_hexdump(data: &[u8]) -> String {
    let mut lines = Vec::new();
    for (chunk_idx, chunk) in data.chunks(16).enumerate() {
        let offset = chunk_idx * 16;
        let hex_parts: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
        let hex_col = format!("{:<47}", hex_parts.join(" "));
        let asc_col: String = chunk
            .iter()
            .map(|&b| if (32..127).contains(&b) { b as char } else { '.' })
            .collect();
        lines.push(format!("{offset:04x}: {hex_col}  {asc_col}"));
    }
    lines.join("\n")
}
