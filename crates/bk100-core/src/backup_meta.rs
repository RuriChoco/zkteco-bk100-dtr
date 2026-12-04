//! Parser for ZKTeco backup/backupdata.dat header and container metadata.

use std::fs;
use std::path::Path;

use crate::user_dat::decode_cstr;
use crate::CoreError;

const INNER_LABEL_OFFSET: usize = 0x420;
const PAYLOAD_OFFSET: usize = 0x820;

/// Device identity, timestamp, and container metadata extracted from backupdata.dat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupMetadata {
    pub format_version: String,
    pub device_serial: String,
    pub timestamp: String,
    pub inner_label: String,
    pub payload_bytes: usize,
    pub file_size: u64,
}

/// Extract format version, serial number, timestamp, inner label, and payload length.
pub fn parse_backup_metadata(path: &Path) -> Result<BackupMetadata, CoreError> {
    let raw = fs::read(path)
        .map_err(|e| CoreError::Io(format!("Could not read '{}': {e}.", path.display())))?;

    let format_version = if raw.len() >= 0x20 {
        decode_cstr(&raw[0x00..0x20])
    } else {
        String::new()
    };
    let device_serial = if raw.len() >= 0x40 {
        decode_cstr(&raw[0x20..0x40])
    } else {
        String::new()
    };
    let timestamp = if raw.len() >= 0xC0 {
        decode_cstr(&raw[0xA0..0xC0])
    } else {
        String::new()
    };
    let inner_label = if raw.len() >= INNER_LABEL_OFFSET + 0x20 {
        decode_cstr(&raw[INNER_LABEL_OFFSET..INNER_LABEL_OFFSET + 0x20])
    } else {
        String::new()
    };
    let payload_bytes = raw.len().saturating_sub(PAYLOAD_OFFSET);

    Ok(BackupMetadata {
        format_version,
        device_serial,
        timestamp,
        inner_label,
        payload_bytes,
        file_size: raw.len() as u64,
    })
}
