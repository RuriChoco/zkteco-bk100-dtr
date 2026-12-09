//! Database integrity, duplicate conflict detection, and BK100 Pro field validation.

use std::collections::{BTreeSet, HashMap};

use crate::session::UsbBackupData;
use crate::user_dat::{
    is_supported_privilege, UserRecord, BK100_RECOMMENDED_PIN2_DIGITS, MAX_NAME_BYTES,
    MAX_PASSWORD_BYTES, MAX_PIN2_BYTES, PRIVILEGE_SUPER_ADMIN, USER_RECORD_SIZE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Pass,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationFinding {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub uid: Option<u16>,
    pub row_index: Option<usize>,
}

/// Validate the full roster against hardware constraints and biometric foreign keys.
pub fn validate_backup(backup: &UsbBackupData) -> Vec<ValidationFinding> {
    let mut findings = Vec::new();
    let mut seen_uids: HashMap<u16, usize> = HashMap::new();
    let mut seen_pin2: HashMap<String, usize> = HashMap::new();
    let mut seen_norm_pin2: HashMap<String, (String, usize)> = HashMap::new();
    let mut seen_cards: HashMap<u32, usize> = HashMap::new();

    let mut dup_uid_found = false;
    let mut dup_pin2_found = false;
    let mut dup_card_found = false;
    let mut field_error_found = false;

    for (idx, user) in backup.users.iter().enumerate() {
        let row_num = idx + 1;

        if user.uid == 0 {
            field_error_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "INVALID_UID".to_string(),
                message: format!(
                    "Row {row_num}: Internal slot 0 is invalid. Assign a slot from 1 to 65535."
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        } else if let Some(&first_idx) = seen_uids.get(&user.uid) {
            dup_uid_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "DUPLICATE_UID".to_string(),
                message: format!(
                    "Duplicate Internal slot {} on rows {} and {row_num}. Keep each internal slot unique to protect fingerprints and faces.",
                    user.uid,
                    first_idx + 1
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        } else {
            seen_uids.insert(user.uid, idx);
        }

        let pin2 = user.user_id.trim();
        if pin2.is_empty() {
            field_error_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "EMPTY_USER_ID".to_string(),
                message: format!(
                    "Row {row_num} ({}): Employee ID cannot be blank. Enter a numeric Employee ID.",
                    display_name(user)
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        } else {
            if pin2 != user.user_id {
                findings.push(ValidationFinding {
                    severity: Severity::Warning,
                    code: "WHITESPACE_USER_ID".to_string(),
                    message: format!(
                        "Employee ID '{}' on row {row_num} has leading or trailing spaces. Remove extra spaces.",
                        user.user_id
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            }
            if user.user_id.len() > MAX_PIN2_BYTES {
                field_error_found = true;
                findings.push(ValidationFinding {
                    severity: Severity::Error,
                    code: "USER_ID_TOO_LONG".to_string(),
                    message: format!(
                        "Employee ID '{}' on row {row_num} exceeds {MAX_PIN2_BYTES} bytes. Shorten the Employee ID.",
                        user.user_id
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            }
            if !pin2.chars().all(|c| c.is_ascii_digit()) {
                findings.push(ValidationFinding {
                    severity: Severity::Warning,
                    code: "NON_NUMERIC_USER_ID".to_string(),
                    message: format!(
                        "Employee ID '{pin2}' on row {row_num} contains letters or symbols. The BK100 Pro keypad only accepts digits."
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            } else if pin2.len() > BK100_RECOMMENDED_PIN2_DIGITS {
                findings.push(ValidationFinding {
                    severity: Severity::Warning,
                    code: "LONG_USER_ID".to_string(),
                    message: format!(
                        "Employee ID '{pin2}' on row {row_num} has {} digits. BK100 Pro displays up to {BK100_RECOMMENDED_PIN2_DIGITS} digits.",
                        pin2.len()
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            }

            if let Some(&first_idx) = seen_pin2.get(pin2) {
                dup_pin2_found = true;
                findings.push(ValidationFinding {
                    severity: Severity::Error,
                    code: "DUPLICATE_USER_ID".to_string(),
                    message: format!(
                        "Employee ID '{pin2}' is already used on row {}. Change one of the duplicate IDs.",
                        first_idx + 1
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            } else {
                seen_pin2.insert(pin2.to_string(), idx);
                if pin2.chars().all(|c| c.is_ascii_digit()) {
                    let norm = normalize_numeric_id(pin2);
                    if let Some((other_pin2, other_idx)) = seen_norm_pin2.get(&norm) {
                        if other_pin2 != pin2 {
                            findings.push(ValidationFinding {
                                severity: Severity::Warning,
                                code: "LEADING_ZERO_COLLISION".to_string(),
                                message: format!(
                                    "Employee ID '{pin2}' (row {row_num}) matches '{other_pin2}' (row {}) without leading zeros. Confirm they are different staff.",
                                    other_idx + 1
                                ),
                                uid: Some(user.uid),
                                row_index: Some(idx),
                            });
                        }
                    } else {
                        seen_norm_pin2.insert(norm, (pin2.to_string(), idx));
                    }
                }
            }
        }

        let name_bytes = user.name.len();
        if name_bytes > MAX_NAME_BYTES {
            field_error_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "NAME_TOO_LONG".to_string(),
                message: format!(
                    "Employee ID '{}' Device Name exceeds {MAX_NAME_BYTES} bytes ({name_bytes} B). Shorten Device Name for the machine and put the complete spelling in Full Legal Name.",
                    user.user_id
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        }
        if !user.name.is_empty() && !user.name.is_ascii() {
            findings.push(ValidationFinding {
                severity: Severity::Warning,
                code: "NON_ASCII_NAME".to_string(),
                message: format!(
                    "Employee ID '{}' Device Name '{}' has non-ASCII characters (like Ñ/ñ). Use plain ASCII in Device Name for the machine and keep Ñ/ñ in Full Legal Name.",
                    user.user_id, user.name
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        }

        let pass_trimmed = user.password.trim();
        if user.privilege == PRIVILEGE_SUPER_ADMIN && pass_trimmed.is_empty() {
            field_error_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "SUPER_ADMIN_PASSWORD_REQUIRED".to_string(),
                message: format!(
                    "Employee ID '{}' is a Super Admin with no passcode. Enter a numeric passcode (up to {MAX_PASSWORD_BYTES} digits) to protect and unlock the BK100 Pro menu.",
                    user.user_id
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        } else if !user.password.is_empty() {
            if user.password.len() > MAX_PASSWORD_BYTES {
                field_error_found = true;
                findings.push(ValidationFinding {
                    severity: Severity::Error,
                    code: "PASSWORD_TOO_LONG".to_string(),
                    message: format!(
                        "Employee ID '{}' passcode exceeds {MAX_PASSWORD_BYTES} digits. Keep passcodes up to {MAX_PASSWORD_BYTES} digits.",
                        user.user_id
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            }
            if !user.password.chars().all(|c| c.is_ascii_digit()) {
                let is_admin = user.privilege == PRIVILEGE_SUPER_ADMIN;
                if is_admin {
                    field_error_found = true;
                }
                findings.push(ValidationFinding {
                    severity: if is_admin {
                        Severity::Error
                    } else {
                        Severity::Warning
                    },
                    code: if is_admin {
                        "SUPER_ADMIN_NON_NUMERIC_PASSWORD".to_string()
                    } else {
                        "NON_NUMERIC_PASSWORD".to_string()
                    },
                    message: format!(
                        "Employee ID '{}' passcode contains non-digits. Use digits only for the BK100 Pro keypad.",
                        user.user_id
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            }
        }

        if user.card != 0 {
            if let Some(&first_idx) = seen_cards.get(&user.card) {
                dup_card_found = true;
                findings.push(ValidationFinding {
                    severity: Severity::Error,
                    code: "DUPLICATE_CARD".to_string(),
                    message: format!(
                        "RFID card #{} is assigned to both row {} and row {row_num}. Assign a unique card number.",
                        user.card,
                        first_idx + 1
                    ),
                    uid: Some(user.uid),
                    row_index: Some(idx),
                });
            } else {
                seen_cards.insert(user.card, idx);
            }
        }

        if !is_supported_privilege(user.privilege) {
            findings.push(ValidationFinding {
                severity: Severity::Warning,
                code: "UNSUPPORTED_ROLE".to_string(),
                message: format!(
                    "Employee ID '{}' on row {row_num} uses role code {}. BK100 Pro supports Employee (0) and Super Admin (14) only.",
                    user.user_id, user.privilege
                ),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        }

        if let Err(err) = user.to_bytes() {
            field_error_found = true;
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "PACK_ERROR".to_string(),
                message: format!("Row {row_num} cannot be encoded: {err}"),
                uid: Some(user.uid),
                row_index: Some(idx),
            });
        }
    }

    let user_uids: BTreeSet<u16> = seen_uids.keys().copied().collect();
    let orphan_fp_uids: Vec<u16> = backup
        .fingerprints_by_uid
        .keys()
        .copied()
        .filter(|uid| !user_uids.contains(uid))
        .collect();
    let orphan_face_uids: Vec<u16> = backup
        .faces_by_uid
        .keys()
        .copied()
        .filter(|uid| !user_uids.contains(uid))
        .collect();

    for uid in &orphan_fp_uids {
        let count = backup.fingerprints_by_uid.get(uid).map_or(0, Vec::len);
        findings.push(ValidationFinding {
            severity: Severity::Warning,
            code: "ORPHAN_FINGERPRINT".to_string(),
            message: format!(
                "Internal slot {uid} has {count} fingerprint template(s) on USB with no matching employee in user.dat."
            ),
            uid: Some(*uid),
            row_index: None,
        });
    }
    for uid in &orphan_face_uids {
        let count = backup.faces_by_uid.get(uid).map_or(0, Vec::len);
        findings.push(ValidationFinding {
            severity: Severity::Warning,
            code: "ORPHAN_FACE".to_string(),
            message: format!(
                "Internal slot {uid} has {count} face template(s) on USB with no matching employee in user.dat."
            ),
            uid: Some(*uid),
            row_index: None,
        });
    }

    if !dup_uid_found {
        findings.push(ValidationFinding {
            severity: Severity::Pass,
            code: "OK_UID_UNIQUE".to_string(),
            message: format!("All {} internal slots are unique.", backup.users.len()),
            uid: None,
            row_index: None,
        });
    }
    if !dup_pin2_found {
        findings.push(ValidationFinding {
            severity: Severity::Pass,
            code: "OK_USER_ID_UNIQUE".to_string(),
            message: format!("All {} Employee IDs are unique.", backup.users.len()),
            uid: None,
            row_index: None,
        });
    }
    if !dup_card_found {
        findings.push(ValidationFinding {
            severity: Severity::Pass,
            code: "OK_CARD_UNIQUE".to_string(),
            message: "No duplicate RFID card numbers.".to_string(),
            uid: None,
            row_index: None,
        });
    }
    if orphan_fp_uids.is_empty() && orphan_face_uids.is_empty() {
        findings.push(ValidationFinding {
            severity: Severity::Pass,
            code: "OK_BIOMETRICS_LINKED".to_string(),
            message: format!(
                "All {} fingerprint(s) and {} face profile(s) link cleanly to existing employees.",
                backup.total_fingerprints(),
                backup.enrolled_face_users()
            ),
            uid: None,
            row_index: None,
        });
    }
    if !field_error_found {
        findings.push(ValidationFinding {
            severity: Severity::Pass,
            code: "OK_BINARY_LAYOUT".to_string(),
            message: format!(
                "All {} employee record(s) serialize cleanly ({} bytes total).",
                backup.users.len(),
                backup.users.len() * USER_RECORD_SIZE
            ),
            uid: None,
            row_index: None,
        });
    }

    findings
}

/// Validate a single draft employee against other existing employees before adding or updating.
pub fn validate_draft(
    backup: &UsbBackupData,
    existing_uid: Option<u16>,
    draft: &UserRecord,
) -> Vec<ValidationFinding> {
    let mut findings = Vec::new();
    let others: Vec<&UserRecord> = backup
        .users
        .iter()
        .filter(|u| Some(u.uid) != existing_uid)
        .collect();

    if draft.uid == 0 {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "INVALID_UID".to_string(),
            message: "Internal slot must be between 1 and 65535.".to_string(),
            uid: Some(draft.uid),
            row_index: None,
        });
    } else if let Some(other) = others.iter().find(|u| u.uid == draft.uid) {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "DUPLICATE_UID".to_string(),
            message: format!(
                "Internal slot {} is already assigned to Employee ID '{}'. Pick a different slot.",
                draft.uid, other.user_id
            ),
            uid: Some(draft.uid),
            row_index: None,
        });
    } else if existing_uid.is_none() && backup.has_biometrics(draft.uid) {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "UID_OWNS_BIOMETRICS".to_string(),
            message: format!(
                "Internal slot {} already holds saved fingerprint or face templates. Use the next safe slot instead.",
                draft.uid
            ),
            uid: Some(draft.uid),
            row_index: None,
        });
    }

    let pin2 = draft.user_id.trim();
    if pin2.is_empty() {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "EMPTY_USER_ID".to_string(),
            message: "Employee ID is required. Enter the ID staff will use on the BK100 Pro."
                .to_string(),
            uid: Some(draft.uid),
            row_index: None,
        });
    } else {
        if pin2.len() > MAX_PIN2_BYTES {
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "USER_ID_TOO_LONG".to_string(),
                message: format!(
                    "Employee ID '{pin2}' exceeds {MAX_PIN2_BYTES} bytes. Shorten it."
                ),
                uid: Some(draft.uid),
                row_index: None,
            });
        }
        if let Some(other) = others.iter().find(|u| u.user_id == pin2) {
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "DUPLICATE_USER_ID".to_string(),
                message: format!(
                    "Employee ID '{pin2}' is already assigned to {}. Enter a different ID.",
                    display_name(other)
                ),
                uid: Some(draft.uid),
                row_index: None,
            });
        } else if pin2.chars().all(|c| c.is_ascii_digit()) {
            let norm = normalize_numeric_id(pin2);
            if let Some(other) = others
                .iter()
                .find(|u| u.user_id.chars().all(|c| c.is_ascii_digit()) && normalize_numeric_id(&u.user_id) == norm)
            {
                findings.push(ValidationFinding {
                    severity: Severity::Warning,
                    code: "LEADING_ZERO_COLLISION".to_string(),
                    message: format!(
                        "Employee ID '{pin2}' numerically matches existing ID '{}'. Confirm they are different staff.",
                        other.user_id
                    ),
                    uid: Some(draft.uid),
                    row_index: None,
                });
            }
        }

        if !pin2.chars().all(|c| c.is_ascii_digit()) {
            findings.push(ValidationFinding {
                severity: Severity::Warning,
                code: "NON_NUMERIC_USER_ID".to_string(),
                message: "BK100 Pro keypad expects numeric Employee IDs.".to_string(),
                uid: Some(draft.uid),
                row_index: None,
            });
        } else if pin2.len() > BK100_RECOMMENDED_PIN2_DIGITS {
            findings.push(ValidationFinding {
                severity: Severity::Warning,
                code: "LONG_USER_ID".to_string(),
                message: format!(
                    "Employee ID has {} digits; BK100 Pro supports up to {BK100_RECOMMENDED_PIN2_DIGITS} digits on screen.",
                    pin2.len()
                ),
                uid: Some(draft.uid),
                row_index: None,
            });
        }
    }

    if draft.name.len() > MAX_NAME_BYTES {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "NAME_TOO_LONG".to_string(),
            message: format!(
                "Device Name is {} bytes, maximum is {MAX_NAME_BYTES} bytes. Shorten Device Name for the machine and enter the complete spelling under Full Legal Name.",
                draft.name.len()
            ),
            uid: Some(draft.uid),
            row_index: None,
        });
    } else if !draft.name.is_empty() && !draft.name.is_ascii() {
        findings.push(ValidationFinding {
            severity: Severity::Warning,
            code: "NON_ASCII_NAME".to_string(),
            message: "Device Name contains non-ASCII characters (like Ñ/ñ) that the BK100 Pro may not display cleanly. Use plain ASCII in Device Name and put Ñ/ñ in Full Legal Name.".to_string(),
            uid: Some(draft.uid),
            row_index: None,
        });
    }

    if draft.privilege == PRIVILEGE_SUPER_ADMIN && draft.password.trim().is_empty() {
        findings.push(ValidationFinding {
            severity: Severity::Error,
            code: "SUPER_ADMIN_PASSWORD_REQUIRED".to_string(),
            message: format!(
                "Super Admin accounts require a numeric passcode (up to {MAX_PASSWORD_BYTES} digits) to protect and unlock the BK100 Pro menu. Enter a passcode."
            ),
            uid: Some(draft.uid),
            row_index: None,
        });
    } else if !draft.password.is_empty() {
        if draft.password.len() > MAX_PASSWORD_BYTES {
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "PASSWORD_TOO_LONG".to_string(),
                message: format!(
                    "Passcode exceeds {MAX_PASSWORD_BYTES} characters. Keep it to {MAX_PASSWORD_BYTES} digits or fewer."
                ),
                uid: Some(draft.uid),
                row_index: None,
            });
        }
        if !draft.password.chars().all(|c| c.is_ascii_digit()) {
            let is_admin = draft.privilege == PRIVILEGE_SUPER_ADMIN;
            findings.push(ValidationFinding {
                severity: if is_admin {
                    Severity::Error
                } else {
                    Severity::Warning
                },
                code: if is_admin {
                    "SUPER_ADMIN_NON_NUMERIC_PASSWORD".to_string()
                } else {
                    "NON_NUMERIC_PASSWORD".to_string()
                },
                message: "Passcode contains non-digits; the BK100 Pro keypad accepts digits only."
                    .to_string(),
                uid: Some(draft.uid),
                row_index: None,
            });
        }
    }

    if draft.card != 0 {
        if let Some(other) = others.iter().find(|u| u.card == draft.card) {
            findings.push(ValidationFinding {
                severity: Severity::Error,
                code: "DUPLICATE_CARD".to_string(),
                message: format!(
                    "RFID Card #{} is already assigned to Employee ID '{}'. Enter a different card number.",
                    draft.card, other.user_id
                ),
                uid: Some(draft.uid),
                row_index: None,
            });
        }
    }

    if !is_supported_privilege(draft.privilege) {
        findings.push(ValidationFinding {
            severity: Severity::Warning,
            code: "UNSUPPORTED_ROLE".to_string(),
            message: format!(
                "Role code {} is outside standard BK100 Pro modes. Select Employee or Super Admin.",
                draft.privilege
            ),
            uid: Some(draft.uid),
            row_index: None,
        });
    }

    findings
}

fn normalize_numeric_id(raw: &str) -> String {
    let trimmed = raw.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

fn display_name(user: &UserRecord) -> String {
    if user.name.is_empty() {
        format!("Employee ID {}", user.user_id)
    } else {
        user.name.clone()
    }
}
