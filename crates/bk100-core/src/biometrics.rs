//! Parsers for ZKTeco BK100 Pro fingerprint (template.fp10) and face (ssrface.dat) templates.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::user_dat::decode_cstr;
use crate::CoreError;

pub const FACE_SLOT_SIZE: usize = 2576;

/// Fingerprint template header linked to a user by internal UID (PIN).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintRecord {
    pub uid: u16,
    pub finger_id: u8,
    pub valid: u8,
    pub size: u16,
}

/// Face template slot linked to a user by internal UID (PIN).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceRecord {
    pub uid: u16,
    pub face_id: u8,
    pub valid: u8,
    pub size: u16,
    pub magic: String,
}

/// Parse variable-length fingerprint records from template.fp10 or template.fp10.1.
pub fn parse_template_fp10(
    path: &Path,
) -> Result<(BTreeMap<u16, Vec<FingerprintRecord>>, Vec<String>), CoreError> {
    let raw = fs::read(path)
        .map_err(|e| CoreError::Io(format!("Could not read '{}': {e}.", path.display())))?;

    let mut by_uid: BTreeMap<u16, Vec<FingerprintRecord>> = BTreeMap::new();
    let mut warnings = Vec::new();
    let mut pos = 0usize;

    while pos + 6 <= raw.len() {
        let size = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
        let uid = u16::from_le_bytes([raw[pos + 2], raw[pos + 3]]);
        let finger_id = raw[pos + 4];
        let valid = raw[pos + 5];

        if size < 6 || pos + size > raw.len() {
            warnings.push(format!(
                "{}: stopped parsing at byte offset {pos} (invalid template size {size}).",
                path.file_name().and_then(|n| n.to_str()).unwrap_or("template.fp10")
            ));
            break;
        }

        by_uid.entry(uid).or_default().push(FingerprintRecord {
            uid,
            finger_id,
            valid,
            size: size as u16,
        });
        pos += size;
    }

    if pos != raw.len() {
        warnings.push(format!(
            "{}: {} trailing unread bytes.",
            path.file_name().and_then(|n| n.to_str()).unwrap_or("template.fp10"),
            raw.len() - pos
        ));
    }

    Ok((by_uid, warnings))
}

/// Parse fixed 2,576-byte face template slots from ssrface.dat.
pub fn parse_ssrface_dat(
    path: &Path,
) -> Result<(BTreeMap<u16, Vec<FaceRecord>>, Vec<String>), CoreError> {
    let raw = fs::read(path)
        .map_err(|e| CoreError::Io(format!("Could not read '{}': {e}.", path.display())))?;

    let mut by_uid: BTreeMap<u16, Vec<FaceRecord>> = BTreeMap::new();
    let mut warnings = Vec::new();

    if raw.len() % FACE_SLOT_SIZE != 0 {
        warnings.push(format!(
            "ssrface.dat size ({} B) is not a multiple of {FACE_SLOT_SIZE} B.",
            raw.len()
        ));
    }

    let slot_count = raw.len() / FACE_SLOT_SIZE;
    for idx in 0..slot_count {
        let offset = idx * FACE_SLOT_SIZE;
        let size = u16::from_le_bytes([raw[offset], raw[offset + 1]]);
        let uid = u16::from_le_bytes([raw[offset + 2], raw[offset + 3]]);
        let face_id = raw[offset + 4];
        let valid = raw[offset + 5];

        if size == 0 && uid == 0 {
            continue;
        }
        let magic = decode_cstr(&raw[offset + 16..offset + 24]);
        by_uid.entry(uid).or_default().push(FaceRecord {
            uid,
            face_id,
            valid,
            size,
            magic,
        });
    }

    Ok((by_uid, warnings))
}
