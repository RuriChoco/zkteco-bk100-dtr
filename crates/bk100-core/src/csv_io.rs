//! Bulk CSV employee roster import (with conflict preview) and export.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

use bk100_env::encoding::{decode_text_lossy, normalize_line_endings};

use crate::session::{set_legal_name_entry, UsbBackupData};
use crate::user_dat::{
    role_label, UserRecord, MAX_NAME_BYTES, MAX_PASSWORD_BYTES, MAX_PIN2_BYTES,
    PRIVILEGE_SUPER_ADMIN,
};
use crate::validator::{validate_backup, ValidationFinding};
use crate::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsvRowAction {
    Add,
    Update,
    Error,
}

#[derive(Debug, Clone)]
pub struct CsvPreviewRow {
    pub row_number: usize,
    pub action: CsvRowAction,
    pub uid: Option<u16>,
    pub user_id: String,
    pub name: String,
    pub role_label: String,
    pub message: String,
    pub record: Option<UserRecord>,
}

#[derive(Debug, Clone)]
pub struct CsvImportPreview {
    pub rows: Vec<CsvPreviewRow>,
    pub merged_users: Vec<UserRecord>,
    pub merged_legal_names: BTreeMap<String, String>,
    pub findings: Vec<ValidationFinding>,
    pub added_count: usize,
    pub updated_count: usize,
    pub error_count: usize,
    pub used_latin1_fallback: bool,
}

/// Parse a staff CSV file, match existing employees by Employee ID, and preview conflicts.
pub fn import_roster_csv(
    path: &Path,
    backup: &UsbBackupData,
) -> Result<CsvImportPreview, CoreError> {
    let raw = fs::read(path)
        .map_err(|e| CoreError::Io(format!("Could not read CSV file '{}': {e}.", path.display())))?;
    let (decoded, used_latin1_fallback) = decode_text_lossy(&raw);
    let normalized = normalize_line_endings(&decoded);

    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(normalized.as_bytes());

    let headers = reader
        .headers()
        .map_err(|e| CoreError::Csv(format!("Could not read CSV header row: {e}.")))?
        .clone();

    let col_map = map_columns(&headers)?;

    let mut merged = backup.users.clone();
    let mut merged_legal = backup.legal_names.clone();
    let mut index_by_pin2: HashMap<String, usize> = merged
        .iter()
        .enumerate()
        .map(|(i, u)| (u.user_id.clone(), i))
        .collect();

    let mut used_uids: BTreeSet<u16> = merged
        .iter()
        .map(|u| u.uid)
        .chain(backup.fingerprints_by_uid.keys().copied())
        .chain(backup.faces_by_uid.keys().copied())
        .collect();
    let mut next_uid: u16 = used_uids.iter().copied().max().unwrap_or(0).saturating_add(1);

    let mut preview_rows = Vec::new();
    let mut added_count = 0usize;
    let mut updated_count = 0usize;
    let mut error_count = 0usize;

    for (record_idx, result) in reader.records().enumerate() {
        let row_num = record_idx + 2;
        let rec = match result {
            Ok(r) => r,
            Err(err) => {
                error_count += 1;
                preview_rows.push(CsvPreviewRow {
                    row_number: row_num,
                    action: CsvRowAction::Error,
                    uid: None,
                    user_id: String::new(),
                    name: String::new(),
                    role_label: String::new(),
                    message: format!("Malformed CSV row {row_num}: {err}"),
                    record: None,
                });
                continue;
            }
        };

        let user_id = get_field(&rec, col_map.employee_id).trim().to_string();
        let name = get_field(&rec, col_map.name).trim().to_string();
        let full_legal_name = col_map
            .full_legal_name
            .map(|i| get_field(&rec, i).trim().to_string())
            .unwrap_or_default();
        let role_raw = col_map.role.map(|i| get_field(&rec, i)).unwrap_or_default();
        let password = col_map
            .password
            .map(|i| get_field(&rec, i).trim().to_string())
            .unwrap_or_default();
        let card_raw = col_map
            .card
            .map(|i| get_field(&rec, i).trim().to_string())
            .unwrap_or_default();
        let group_raw = col_map
            .group
            .map(|i| get_field(&rec, i).trim().to_string())
            .unwrap_or_default();

        if user_id.is_empty() && name.is_empty() {
            continue;
        }

        if user_id.is_empty() {
            error_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Error,
                uid: None,
                user_id,
                name,
                role_label: String::new(),
                message: format!("Row {row_num}: Employee ID is empty."),
                record: None,
            });
            continue;
        }
        if user_id.len() > MAX_PIN2_BYTES {
            error_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Error,
                uid: None,
                user_id,
                name,
                role_label: String::new(),
                message: format!("Row {row_num}: Employee ID exceeds {MAX_PIN2_BYTES} bytes."),
                record: None,
            });
            continue;
        }
        if name.len() > MAX_NAME_BYTES {
            error_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Error,
                uid: None,
                user_id,
                name: name.clone(),
                role_label: String::new(),
                message: format!(
                    "Row {row_num}: Name '{name}' is {} bytes (max {MAX_NAME_BYTES} bytes).",
                    name.len()
                ),
                record: None,
            });
            continue;
        }
        if password.len() > MAX_PASSWORD_BYTES {
            error_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Error,
                uid: None,
                user_id,
                name,
                role_label: String::new(),
                message: format!("Row {row_num}: Passcode exceeds {MAX_PASSWORD_BYTES} bytes."),
                record: None,
            });
            continue;
        }

        let privilege = match parse_role(role_raw) {
            Ok(p) => p,
            Err(msg) => {
                error_count += 1;
                preview_rows.push(CsvPreviewRow {
                    row_number: row_num,
                    action: CsvRowAction::Error,
                    uid: None,
                    user_id,
                    name,
                    role_label: role_raw.to_string(),
                    message: format!("Row {row_num}: {msg}"),
                    record: None,
                });
                continue;
            }
        };

        let card: u32 = if card_raw.is_empty() {
            0
        } else {
            match card_raw.parse::<u32>() {
                Ok(c) => c,
                Err(_) => {
                    error_count += 1;
                    preview_rows.push(CsvPreviewRow {
                        row_number: row_num,
                        action: CsvRowAction::Error,
                        uid: None,
                        user_id,
                        name,
                        role_label: role_label(privilege),
                        message: format!("Row {row_num}: Invalid card number '{card_raw}'."),
                        record: None,
                    });
                    continue;
                }
            }
        };

        let group: u8 = if group_raw.is_empty() {
            1
        } else {
            match group_raw.parse::<u8>() {
                Ok(g) if g >= 1 => g,
                _ => {
                    error_count += 1;
                    preview_rows.push(CsvPreviewRow {
                        row_number: row_num,
                        action: CsvRowAction::Error,
                        uid: None,
                        user_id,
                        name,
                        role_label: role_label(privilege),
                        message: format!("Row {row_num}: Invalid access group '{group_raw}'."),
                        record: None,
                    });
                    continue;
                }
            }
        };

        if let Some(&existing_idx) = index_by_pin2.get(&user_id) {
            let existing = &merged[existing_idx];
            let effective_password = if col_map.password.is_some() {
                password
            } else {
                existing.password.clone()
            };
            if privilege == PRIVILEGE_SUPER_ADMIN
                && (effective_password.is_empty()
                    || !effective_password.chars().all(|c| c.is_ascii_digit()))
            {
                error_count += 1;
                preview_rows.push(CsvPreviewRow {
                    row_number: row_num,
                    action: CsvRowAction::Error,
                    uid: Some(existing.uid),
                    user_id,
                    name,
                    role_label: role_label(privilege),
                    message: format!(
                        "Row {row_num}: Super Admin accounts require a numeric passcode (up to {MAX_PASSWORD_BYTES} digits)."
                    ),
                    record: None,
                });
                continue;
            }
            // Preserve internal UID and timezone slots so biometrics stay linked.
            let updated = UserRecord {
                uid: existing.uid,
                privilege,
                password: effective_password,
                name,
                card: if col_map.card.is_some() {
                    card
                } else {
                    existing.card
                },
                group: if col_map.group.is_some() {
                    group
                } else {
                    existing.group
                },
                timezones: existing.timezones,
                user_id: user_id.clone(),
            };
            merged[existing_idx] = updated.clone();
            if col_map.full_legal_name.is_some() {
                set_legal_name_entry(
                    &mut merged_legal,
                    &updated.user_id,
                    &updated.name,
                    &full_legal_name,
                );
            }
            updated_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Update,
                uid: Some(updated.uid),
                user_id: updated.user_id.clone(),
                name: updated.name.clone(),
                role_label: role_label(updated.privilege),
                message: format!("Updates existing employee (keeps slot {}).", updated.uid),
                record: Some(updated),
            });
        } else {
            if privilege == PRIVILEGE_SUPER_ADMIN
                && (password.is_empty() || !password.chars().all(|c| c.is_ascii_digit()))
            {
                error_count += 1;
                preview_rows.push(CsvPreviewRow {
                    row_number: row_num,
                    action: CsvRowAction::Error,
                    uid: None,
                    user_id,
                    name,
                    role_label: role_label(privilege),
                    message: format!(
                        "Row {row_num}: Super Admin accounts require a numeric passcode (up to {MAX_PASSWORD_BYTES} digits)."
                    ),
                    record: None,
                });
                continue;
            }
            while used_uids.contains(&next_uid) && next_uid < u16::MAX {
                next_uid += 1;
            }
            if next_uid == 0 || used_uids.contains(&next_uid) {
                error_count += 1;
                preview_rows.push(CsvPreviewRow {
                    row_number: row_num,
                    action: CsvRowAction::Error,
                    uid: None,
                    user_id,
                    name,
                    role_label: role_label(privilege),
                    message: format!("Row {row_num}: No free internal UID slots remaining."),
                    record: None,
                });
                continue;
            }
            let assigned_uid = next_uid;
            used_uids.insert(assigned_uid);
            next_uid = next_uid.saturating_add(1);

            let new_rec = UserRecord {
                uid: assigned_uid,
                privilege,
                password,
                name,
                card,
                group,
                timezones: [0, 0, 0, 0],
                user_id: user_id.clone(),
            };
            let new_idx = merged.len();
            merged.push(new_rec.clone());
            index_by_pin2.insert(user_id.clone(), new_idx);
            if col_map.full_legal_name.is_some() {
                set_legal_name_entry(
                    &mut merged_legal,
                    &user_id,
                    &new_rec.name,
                    &full_legal_name,
                );
            }
            added_count += 1;
            preview_rows.push(CsvPreviewRow {
                row_number: row_num,
                action: CsvRowAction::Add,
                uid: Some(assigned_uid),
                user_id: new_rec.user_id.clone(),
                name: new_rec.name.clone(),
                role_label: role_label(new_rec.privilege),
                message: format!("Adds new employee (assigned safe slot {assigned_uid})."),
                record: Some(new_rec),
            });
        }
    }

    let mut preview_backup = backup.clone();
    preview_backup.users = merged.clone();
    let findings = validate_backup(&preview_backup);

    Ok(CsvImportPreview {
        rows: preview_rows,
        merged_users: merged,
        merged_legal_names: merged_legal,
        findings,
        added_count,
        updated_count,
        error_count,
        used_latin1_fallback,
    })
}

/// Write an empty CSV roster template with the canonical column headers.
pub fn export_roster_csv_template(target: &Path) -> Result<(), CoreError> {
    let mut writer = csv::Writer::from_path(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create CSV template '{}': {e}.",
            target.display()
        ))
    })?;
    writer
        .write_record([
            "employee_id",
            "name",
            "full_legal_name",
            "role",
            "password",
            "card",
            "group",
        ])
        .map_err(|e| CoreError::Csv(format!("Failed writing CSV template header: {e}")))?;
    writer
        .flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing CSV template: {e}")))?;
    Ok(())
}

/// Export the current roster to a clean UTF-8 CSV file for HR records.
pub fn export_roster_csv(backup: &UsbBackupData, target: &Path) -> Result<usize, CoreError> {
    let mut writer = csv::Writer::from_path(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create CSV file '{}': {e}.",
            target.display()
        ))
    })?;

    writer
        .write_record([
            "employee_id",
            "name",
            "full_legal_name",
            "role",
            "password",
            "card",
            "group",
            "biometrics",
        ])
        .map_err(|e| CoreError::Csv(format!("Failed writing CSV header: {e}")))?;

    for user in &backup.users {
        writer
            .write_record([
                user.user_id.as_str(),
                user.name.as_str(),
                backup.effective_legal_name(user).as_str(),
                role_label(user.privilege).as_str(),
                user.password.as_str(),
                &user.card.to_string(),
                &user.group.to_string(),
                &backup.biometrics_summary(user.uid),
            ])
            .map_err(|e| CoreError::Csv(format!("Failed writing CSV row: {e}")))?;
    }

    writer
        .flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing CSV file: {e}")))?;
    Ok(backup.users.len())
}

struct ColumnMap {
    employee_id: usize,
    name: usize,
    full_legal_name: Option<usize>,
    role: Option<usize>,
    password: Option<usize>,
    card: Option<usize>,
    group: Option<usize>,
}

fn map_columns(headers: &csv::StringRecord) -> Result<ColumnMap, CoreError> {
    let mut employee_id = None;
    let mut name = None;
    let mut full_name_col = None;
    let mut full_legal_name = None;
    let mut role = None;
    let mut password = None;
    let mut card = None;
    let mut group = None;

    for (idx, h) in headers.iter().enumerate() {
        let key = h.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        match key.as_str() {
            "employee_id" | "emp_id" | "user_id" | "id" | "pin2" | "badge" => {
                employee_id.get_or_insert(idx);
            }
            "name" | "employee_name" | "device_name" => {
                name.get_or_insert(idx);
            }
            "full_name" => {
                full_name_col.get_or_insert(idx);
            }
            "full_legal_name" | "legal_name" | "export_name" | "dpwh_name" => {
                full_legal_name.get_or_insert(idx);
            }
            "role" | "privilege" => {
                role.get_or_insert(idx);
            }
            "password" | "passcode" | "pin" => {
                password.get_or_insert(idx);
            }
            "card" | "card_number" | "rfid" => {
                card.get_or_insert(idx);
            }
            "group" | "access_group" => {
                group.get_or_insert(idx);
            }
            _ => {}
        }
    }

    if name.is_none() {
        name = full_name_col;
    } else if full_legal_name.is_none() {
        full_legal_name = full_name_col;
    }

    let employee_id = employee_id.ok_or_else(|| {
        CoreError::Csv(
            "CSV is missing an 'employee_id' (or 'id') column. Add an 'employee_id' header and try again."
                .to_string(),
        )
    })?;
    let name = name.ok_or_else(|| {
        CoreError::Csv(
            "CSV is missing a 'name' (or 'employee_name') column. Add a 'name' header and try again."
                .to_string(),
        )
    })?;

    Ok(ColumnMap {
        employee_id,
        name,
        full_legal_name,
        role,
        password,
        card,
        group,
    })
}

fn get_field(rec: &csv::StringRecord, idx: usize) -> &str {
    rec.get(idx).unwrap_or("")
}

fn parse_role(raw: &str) -> Result<u8, String> {
    let norm = raw.trim().to_ascii_lowercase();
    match norm.as_str() {
        "" | "0" | "employee" | "user" | "user mode" | "usermode" | "staff" => Ok(0),
        "14" | "super admin" | "super_admin" | "superadmin" | "admin" => Ok(14),
        _ => Err(format!(
            "Unrecognized role '{raw}'. BK100 Pro supports Employee (0) or Super Admin (14)."
        )),
    }
}
