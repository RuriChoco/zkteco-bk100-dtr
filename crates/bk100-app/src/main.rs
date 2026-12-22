#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
//! Entry point and Rust FFI implementation for ZKTeco BK100Pro for DPWH R-IX.

mod bridge;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use bk100_core::attlog::{
    analyze_dtr, analyze_dtr_with_rules, available_dtr_months, export_dtr_daily_csv,
    export_dtr_raw_csv, DtrIssueSeverity, DtrRules,
};
use bk100_core::config::{evaluate_config, export_diagnostic_report, ConfigSeverity};
use bk100_core::csv_io::{export_roster_csv, export_roster_csv_template, CsvRowAction};
use bk100_core::dpwh_dtr::{export_dpwh_dtr_folder, export_dpwh_template_xls};
use bk100_core::session::AppSession;
use bk100_core::user_dat::{format_hexdump, role_label, UserRecord};
use bk100_core::validator::{validate_draft, Severity};
use bk100_core::xlsx_io::{export_dtr_daily_xlsx, export_dtr_raw_xlsx, export_roster_xlsx};
use bk100_env::filesystem::{clean_display_path, detect_usb_drives};
use bk100_env::paths::local_backup_dir;
use bk100_env::permissions::EnvSeverity;
use chrono::NaiveDate;

use crate::bridge::ffi;

static SESSION: OnceLock<Mutex<AppSession>> = OnceLock::new();
static VERIFY_UI_MODE: AtomicBool = AtomicBool::new(false);

fn session() -> &'static Mutex<AppSession> {
    SESSION.get_or_init(|| {
        if VERIFY_UI_MODE.load(Ordering::Relaxed) {
            Mutex::new(AppSession::new())
        } else {
            Mutex::new(AppSession::with_local_storage())
        }
    })
}

fn severity_to_str(sev: Severity) -> String {
    match sev {
        Severity::Error => "error".to_string(),
        Severity::Warning => "warning".to_string(),
        Severity::Pass => "pass".to_string(),
    }
}

fn env_severity_to_str(sev: EnvSeverity) -> String {
    match sev {
        EnvSeverity::Pass => "pass".to_string(),
        EnvSeverity::Warning => "warning".to_string(),
        EnvSeverity::Error => "error".to_string(),
    }
}

fn build_snapshot(guard: &AppSession) -> ffi::SessionSnapshot {
    let preflight_items: Vec<ffi::PreflightItem> = guard
        .preflight
        .as_ref()
        .map(|p| {
            p.checks
                .iter()
                .map(|c| ffi::PreflightItem {
                    severity: env_severity_to_str(c.severity),
                    code: c.code.clone(),
                    message: c.message.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    if let Some(err_msg) = &guard.last_error {
        return ffi::SessionSnapshot {
            view_state: "error".to_string(),
            is_new_database: false,
            folder_path: String::new(),
            folder_display: String::new(),
            summary_text: "Could not load USB folder".to_string(),
            error_message: err_msg.clone(),
            is_dirty: false,
            can_undo: false,
            can_save: false,
            error_count: 1,
            warning_count: 0,
            device_serial: String::new(),
            backup_timestamp: String::new(),
            fp10_1_status: String::new(),
            next_safe_uid: 1,
            suggested_user_id: "1".to_string(),
            employees: Vec::new(),
            findings: Vec::new(),
            preflight: preflight_items,
            files: Vec::new(),
        };
    }

    let Some(backup) = &guard.backup else {
        return ffi::SessionSnapshot {
            view_state: "empty".to_string(),
            is_new_database: false,
            folder_path: String::new(),
            folder_display: String::new(),
            summary_text: "No USB drive loaded".to_string(),
            error_message: String::new(),
            is_dirty: false,
            can_undo: false,
            can_save: false,
            error_count: 0,
            warning_count: 0,
            device_serial: String::new(),
            backup_timestamp: String::new(),
            fp10_1_status: String::new(),
            next_safe_uid: 1,
            suggested_user_id: "1".to_string(),
            employees: Vec::new(),
            findings: Vec::new(),
            preflight: preflight_items,
            files: Vec::new(),
        };
    };

    let findings = guard.findings();
    let error_count = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let warning_count = findings
        .iter()
        .filter(|f| f.severity == Severity::Warning)
        .count();

    let employees: Vec<ffi::EmployeeRow> = backup
        .users
        .iter()
        .enumerate()
        .map(|(idx, user)| {
            let has_error = findings
                .iter()
                .any(|f| f.severity == Severity::Error && f.row_index == Some(idx));
            let has_warning = findings
                .iter()
                .any(|f| f.severity == Severity::Warning && f.row_index == Some(idx));
            let hex_dump = user
                .to_bytes()
                .map(|b| format_hexdump(&b))
                .unwrap_or_else(|e| format!("Encoding error: {e}"));

            ffi::EmployeeRow {
                uid: user.uid,
                user_id: user.user_id.clone(),
                name: user.name.clone(),
                full_legal_name: backup.full_legal_name(&user.user_id).to_string(),
                privilege: user.privilege,
                role_label: role_label(user.privilege),
                password: user.password.clone(),
                card: user.card,
                group: user.group,
                biometrics: backup.biometrics_summary(user.uid),
                biometrics_tech: backup.biometrics_technical(user.uid),
                has_biometrics: backup.has_biometrics(user.uid),
                status: guard.row_status(idx, user, &findings),
                has_error,
                has_warning,
                hex_dump,
            }
        })
        .collect();

    let finding_items: Vec<ffi::FindingItem> = findings
        .iter()
        .map(|f| ffi::FindingItem {
            severity: severity_to_str(f.severity),
            code: f.code.clone(),
            message: f.message.clone(),
            uid: f.uid.unwrap_or(0),
            row_index: f.row_index.map(|i| i as i32).unwrap_or(-1),
        })
        .collect();

    let files: Vec<ffi::FileInventoryItem> = backup
        .files_found
        .iter()
        .map(|(name, &size_bytes)| ffi::FileInventoryItem {
            name: name.clone(),
            size_bytes,
        })
        .collect();

    let drives = detect_usb_drives();
    let clean_folder = if backup.folder.as_os_str().is_empty() {
        std::path::PathBuf::new()
    } else {
        clean_display_path(&backup.folder)
    };
    let clean_folder_str = clean_folder.to_string_lossy().to_string();
    let matched_drive = if clean_folder.as_os_str().is_empty() {
        None
    } else {
        drives.iter().find(|d| {
            let d_clean = clean_display_path(&d.path);
            d_clean == clean_folder
                || (cfg!(windows)
                    && d_clean
                        .to_string_lossy()
                        .eq_ignore_ascii_case(&clean_folder_str))
        })
    };
    let folder_display = if clean_folder.as_os_str().is_empty() {
        "New user.dat (not saved yet)".to_string()
    } else if let Some(drive) = matched_drive {
        let fs_tag = if drive.fs_type.is_empty() {
            "USB".to_string()
        } else {
            drive.fs_type.to_ascii_uppercase()
        };
        let label_text = if drive.label.starts_with("USB Drive") {
            format!("{} ({fs_tag})", drive.label)
        } else {
            format!("USB Drive: {} ({fs_tag})", drive.label)
        };
        if guard.is_new_database {
            format!("New user.dat -> {label_text}")
        } else {
            label_text
        }
    } else if guard.is_new_database {
        format!("New user.dat -> Folder: {}", clean_folder.display())
    } else {
        format!("Folder: {}", clean_folder.display())
    };

    let problem_count = error_count + warning_count;
    let is_dirty = guard.is_dirty();
    let can_save = error_count == 0 && !backup.users.is_empty();
    let save_state = if error_count > 0 {
        "Fix problems before saving"
    } else if is_dirty {
        "Unsaved changes"
    } else {
        "Ready to save"
    };
    let summary_text = format!(
        "{} employee{} | {} problem{} | {save_state}",
        backup.users.len(),
        if backup.users.len() == 1 { "" } else { "s" },
        problem_count,
        if problem_count == 1 { "" } else { "s" }
    );

    let (device_serial, backup_timestamp) = match &backup.backup_meta {
        Some(meta) => (meta.device_serial.clone(), meta.timestamp.clone()),
        None => (String::new(), String::new()),
    };

    let fp10_1_status = match backup.fp10_1_matches {
        Some(true) => "Matches template.fp10".to_string(),
        Some(false) => "Differs from template.fp10".to_string(),
        None => "Not present".to_string(),
    };

    ffi::SessionSnapshot {
        view_state: "loaded".to_string(),
        is_new_database: guard.is_new_database,
        folder_path: clean_folder_str,
        folder_display,
        summary_text,
        error_message: String::new(),
        is_dirty,
        can_undo: guard.can_undo(),
        can_save,
        error_count,
        warning_count,
        device_serial,
        backup_timestamp,
        fp10_1_status,
        next_safe_uid: backup.next_safe_uid(),
        suggested_user_id: backup.next_suggested_user_id(),
        employees,
        findings: finding_items,
        preflight: preflight_items,
        files,
    }
}

pub fn rust_detect_usb_drives() -> Vec<ffi::DriveInfo> {
    detect_usb_drives()
        .into_iter()
        .map(|d| ffi::DriveInfo {
            path: d.path.to_string_lossy().to_string(),
            label: d.label,
            fs_type: d.fs_type,
            is_fat32: d.is_fat32,
            has_user_dat: d.has_user_dat,
        })
        .collect()
}

pub fn rust_get_snapshot() -> ffi::SessionSnapshot {
    let guard = session().lock().expect("session lock");
    build_snapshot(&guard)
}

pub fn rust_load_folder(folder: &str) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    match guard.load_folder(Path::new(folder)) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: format!("Loaded folder {folder}."),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_create_new_user_dat(folder: &str) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    let target = if folder.trim().is_empty() {
        None
    } else {
        Some(Path::new(folder.trim()))
    };
    match guard.create_new_database(target) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: "Created a new user.dat from the BK100 Pro template. Add employees or import a CSV, then click Save to USB Drive.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_clear_session() -> ffi::SessionSnapshot {
    let mut guard = session().lock().expect("session lock");
    guard.clear_to_empty();
    build_snapshot(&guard)
}

#[allow(clippy::too_many_arguments)]
fn parse_draft_record(
    uid: u16,
    user_id: &str,
    name: &str,
    privilege: u8,
    password: &str,
    card_str: &str,
    group: u8,
    timezones: [u16; 4],
) -> Result<UserRecord, String> {
    let card_trimmed = card_str.trim();
    let card = if card_trimmed.is_empty() {
        0
    } else {
        card_trimmed.parse::<u32>().map_err(|_| {
            "RFID Card # must be a whole number from 0 to 4294967295.".to_string()
        })?
    };

    Ok(UserRecord {
        uid,
        privilege,
        password: password.trim().to_string(),
        name: name.trim().to_string(),
        card,
        group: group.max(1),
        timezones,
        user_id: user_id.trim().to_string(),
    })
}

#[allow(clippy::too_many_arguments)]
pub fn rust_validate_draft(
    is_edit: bool,
    existing_uid: u16,
    uid: u16,
    user_id: &str,
    name: &str,
    privilege: u8,
    password: &str,
    card_str: &str,
    group: u8,
) -> ffi::DraftValidationResult {
    let guard = session().lock().expect("session lock");
    let Some(backup) = &guard.backup else {
        return ffi::DraftValidationResult {
            has_errors: true,
            has_warnings: false,
            summary: "[Error] No USB folder is loaded.".to_string(),
        };
    };

    let existing_tz = if is_edit {
        backup
            .users
            .iter()
            .find(|u| u.uid == existing_uid)
            .map(|u| u.timezones)
            .unwrap_or([0, 0, 0, 0])
    } else {
        [0, 0, 0, 0]
    };

    let record = match parse_draft_record(
        uid,
        user_id,
        name,
        privilege,
        password,
        card_str,
        group,
        existing_tz,
    ) {
        Ok(r) => r,
        Err(msg) => {
            return ffi::DraftValidationResult {
                has_errors: true,
                has_warnings: false,
                summary: format!("[Error] {msg}"),
            };
        }
    };

    let findings = validate_draft(backup, is_edit.then_some(existing_uid), &record);
    let has_errors = findings.iter().any(|f| f.severity == Severity::Error);
    let has_warnings = findings.iter().any(|f| f.severity == Severity::Warning);

    if findings.is_empty() {
        return ffi::DraftValidationResult {
            has_errors: false,
            has_warnings: false,
            summary: "[Ready] No conflicts found.".to_string(),
        };
    }

    let lines: Vec<String> = findings
        .iter()
        .map(|f| {
            let tag = match f.severity {
                Severity::Error => "[Error]",
                Severity::Warning => "[Warning]",
                Severity::Pass => "[Ready]",
            };
            format!("{tag} {}", f.message)
        })
        .collect();

    ffi::DraftValidationResult {
        has_errors,
        has_warnings,
        summary: lines.join("\n"),
    }
}

pub fn rust_add_employee(
    uid: u16,
    user_id: &str,
    name: &str,
    full_legal_name: &str,
    privilege: u8,
    password: &str,
    card_str: &str,
    group: u8,
) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    let record = match parse_draft_record(
        uid,
        user_id,
        name,
        privilege,
        password,
        card_str,
        group,
        [0, 0, 0, 0],
    ) {
        Ok(r) => r,
        Err(msg) => {
            return ffi::ActionResult {
                ok: false,
                message: msg,
                backup_path: String::new(),
                saved_path: String::new(),
            };
        }
    };

    match guard.add_user_with_legal_name(record, full_legal_name) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: "Employee added.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_edit_employee(
    original_uid: u16,
    user_id: &str,
    name: &str,
    full_legal_name: &str,
    privilege: u8,
    password: &str,
    card_str: &str,
    group: u8,
) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    let existing_tz = guard
        .backup
        .as_ref()
        .and_then(|b| b.users.iter().find(|u| u.uid == original_uid))
        .map(|u| u.timezones)
        .unwrap_or([0, 0, 0, 0]);

    let record = match parse_draft_record(
        original_uid,
        user_id,
        name,
        privilege,
        password,
        card_str,
        group,
        existing_tz,
    ) {
        Ok(r) => r,
        Err(msg) => {
            return ffi::ActionResult {
                ok: false,
                message: msg,
                backup_path: String::new(),
                saved_path: String::new(),
            };
        }
    };

    match guard.edit_user_with_legal_name(original_uid, record, full_legal_name) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: "Employee updated.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_remove_employee(uid: u16) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    match guard.remove_user(uid) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: "Employee removed. Press Ctrl+Z or Undo to restore.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_remove_employees(uids: &[u16]) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    match guard.remove_users(uids) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!(
                "Removed {count} employee{}. Press Ctrl+Z or Undo to restore.",
                if count == 1 { "" } else { "s" }
            ),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_undo() -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    if guard.undo() {
        ffi::ActionResult {
            ok: true,
            message: "Undid last employee change.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        }
    } else {
        ffi::ActionResult {
            ok: false,
            message: "Nothing to undo.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        }
    }
}

pub fn rust_preview_csv(csv_path: &str) -> ffi::CsvPreviewResult {
    let mut guard = session().lock().expect("session lock");
    match guard.preview_csv(Path::new(csv_path)) {
        Ok(preview) => {
            let blocking: Vec<String> = preview
                .findings
                .iter()
                .filter(|f| f.severity == Severity::Error)
                .map(|f| f.message.clone())
                .collect();
            let rows = preview
                .rows
                .into_iter()
                .map(|r| ffi::CsvPreviewRowItem {
                    row_number: r.row_number,
                    action: match r.action {
                        CsvRowAction::Add => "Add".to_string(),
                        CsvRowAction::Update => "Update".to_string(),
                        CsvRowAction::Error => "Error".to_string(),
                    },
                    uid: r.uid.unwrap_or(0),
                    user_id: r.user_id,
                    name: r.name,
                    role_label: r.role_label,
                    message: r.message,
                })
                .collect();

            ffi::CsvPreviewResult {
                ok: true,
                error_message: String::new(),
                added_count: preview.added_count,
                updated_count: preview.updated_count,
                error_count: preview.error_count,
                used_latin1_fallback: preview.used_latin1_fallback,
                has_blocking_conflicts: !blocking.is_empty(),
                conflict_summary: blocking.join("\n"),
                rows,
            }
        }
        Err(msg) => ffi::CsvPreviewResult {
            ok: false,
            error_message: msg,
            added_count: 0,
            updated_count: 0,
            error_count: 1,
            used_latin1_fallback: false,
            has_blocking_conflicts: true,
            conflict_summary: String::new(),
            rows: Vec::new(),
        },
    }
}

pub fn rust_commit_csv() -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    match guard.commit_last_csv() {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Imported {count} employee row(s)."),
            backup_path: String::new(),
            saved_path: String::new(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_csv(target_path: &str) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(backup) = &guard.backup else {
        return ffi::ActionResult {
            ok: false,
            message: "Load a USB drive or folder before exporting CSV.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    match export_roster_csv(backup, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} employee(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_csv_template(target_path: &str) -> ffi::ActionResult {
    match export_roster_csv_template(Path::new(target_path)) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: format!("Saved CSV template to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_roster_xlsx(target_path: &str) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(backup) = &guard.backup else {
        return ffi::ActionResult {
            ok: false,
            message: "Load a USB drive or folder before exporting Excel.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    match export_roster_xlsx(backup, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} employee(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_local_backup_dir() -> String {
    local_backup_dir().to_string_lossy().to_string()
}

pub fn rust_save_to_usb(target_dir: &str) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    let target = if target_dir.trim().is_empty() {
        None
    } else {
        Some(Path::new(target_dir.trim()))
    };

    match guard.save_to_usb(target) {
        Ok(report) => ffi::ActionResult {
            ok: true,
            message: format!(
                "Saved {} employee(s) ({} bytes) to {}. Read-back check passed.",
                report.record_count,
                report.byte_len,
                report.target_path.display()
            ),
            backup_path: report
                .backup_path
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            saved_path: report.target_path.to_string_lossy().to_string(),
        },
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

fn parse_optional_date(raw: &str) -> Option<NaiveDate> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else {
        NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()
    }
}

pub fn rust_load_attlog(path: &str) -> ffi::ActionResult {
    let mut guard = session().lock().expect("session lock");
    match guard.load_attlog_file(Path::new(path)) {
        Ok(()) => {
            let count = guard.attlog.as_ref().map_or(0, |a| a.punches.len());
            ffi::ActionResult {
                ok: true,
                message: format!("Loaded {count} attendance punch(es) from {path}."),
                backup_path: String::new(),
                saved_path: String::new(),
            }
        }
        Err(msg) => ffi::ActionResult {
            ok: false,
            message: msg,
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_clear_attlog() {
    let mut guard = session().lock().expect("session lock");
    guard.clear_attlog();
}

#[allow(clippy::too_many_arguments)]
pub fn rust_get_dtr_snapshot(
    from_date: &str,
    to_date: &str,
    query: &str,
    issues_only: bool,
    auto_half_day: bool,
    weekend_as_ot: bool,
    auto_extra_punch_ot: bool,
) -> ffi::DtrSnapshot {
    let guard = session().lock().expect("session lock");

    if let Some(err_msg) = &guard.attlog_error {
        return ffi::DtrSnapshot {
            view_state: "error".to_string(),
            source_path: String::new(),
            summary_text: "Could not read attendance log".to_string(),
            error_message: err_msg.clone(),
            min_date: String::new(),
            max_date: String::new(),
            total_punches: 0,
            filtered_punches_count: 0,
            issue_count: 1,
            available_months: Vec::new(),
            daily_rows: Vec::new(),
            issues: Vec::new(),
        };
    }

    let Some(att) = &guard.attlog else {
        return ffi::DtrSnapshot {
            view_state: "empty".to_string(),
            source_path: String::new(),
            summary_text: "No attendance log loaded".to_string(),
            error_message: String::new(),
            min_date: String::new(),
            max_date: String::new(),
            total_punches: 0,
            filtered_punches_count: 0,
            issue_count: 0,
            available_months: Vec::new(),
            daily_rows: Vec::new(),
            issues: Vec::new(),
        };
    };

    let available_months: Vec<ffi::DtrMonthOptionItem> = available_dtr_months(att)
        .into_iter()
        .map(|m| ffi::DtrMonthOptionItem {
            ym_key: m.ym_key,
            label: m.label,
            clean_label: m.clean_label,
            start_date: m.start_date,
            end_date: m.end_date,
            is_upcoming: m.is_upcoming,
        })
        .collect();

    let from = parse_optional_date(from_date);
    let to = parse_optional_date(to_date);
    let rules = DtrRules {
        auto_half_day,
        weekend_as_ot,
        auto_extra_punch_ot,
    };
    let report = analyze_dtr_with_rules(att, from, to, query, issues_only, rules);

    let daily_rows: Vec<ffi::DtrDailyRowItem> = report
        .daily_rows
        .iter()
        .map(|r| ffi::DtrDailyRowItem {
            date: r.date.clone(),
            employee_id: r.employee_id.clone(),
            employee_name: r.employee_name.clone(),
            am_in: r.am_in.clone(),
            am_out: r.am_out.clone(),
            pm_in: r.pm_in.clone(),
            pm_out: r.pm_out.clone(),
            ot_am_in: r.ot_am_in.clone(),
            ot_am_out: r.ot_am_out.clone(),
            ot_pm_in: r.ot_pm_in.clone(),
            ot_pm_out: r.ot_pm_out.clone(),
            total_hours: r.total_hours.clone(),
            punch_count: r.punch_count,
            status: r.status.clone(),
            has_issue: r.has_issue,
        })
        .collect();

    let issues: Vec<ffi::DtrIssueItem> = report
        .issues
        .iter()
        .map(|i| ffi::DtrIssueItem {
            severity: match i.severity {
                DtrIssueSeverity::Error => "error".to_string(),
                DtrIssueSeverity::Warning => "warning".to_string(),
            },
            code: i.code.clone(),
            date: i.date.clone(),
            employee_id: i.employee_id.clone(),
            message: i.message.clone(),
        })
        .collect();

    let total_punches = att.punches.len();
    let filtered_punches_count = report.filtered_punches.len();
    let issue_count = issues.len();
    let summary_text = format!(
        "{filtered_punches_count} punch{} | {} daily row{} | {issue_count} issue{}",
        if filtered_punches_count == 1 { "" } else { "es" },
        daily_rows.len(),
        if daily_rows.len() == 1 { "" } else { "s" },
        if issue_count == 1 { "" } else { "s" }
    );

    ffi::DtrSnapshot {
        view_state: "loaded".to_string(),
        source_path: att.source_path.to_string_lossy().to_string(),
        summary_text,
        error_message: String::new(),
        min_date: att
            .min_date
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        max_date: att
            .max_date
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default(),
        total_punches,
        filtered_punches_count,
        issue_count,
        available_months,
        daily_rows,
        issues,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rust_export_dtr_daily_csv(
    from_date: &str,
    to_date: &str,
    query: &str,
    issues_only: bool,
    auto_half_day: bool,
    weekend_as_ot: bool,
    auto_extra_punch_ot: bool,
    target_path: &str,
) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(att) = &guard.attlog else {
        return ffi::ActionResult {
            ok: false,
            message: "Load an attendance log file before exporting CSV.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    let rules = DtrRules {
        auto_half_day,
        weekend_as_ot,
        auto_extra_punch_ot,
    };
    let report = analyze_dtr_with_rules(
        att,
        parse_optional_date(from_date),
        parse_optional_date(to_date),
        query,
        issues_only,
        rules,
    );
    match export_dtr_daily_csv(&report.daily_rows, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} daily DTR row(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_dtr_raw_csv(
    from_date: &str,
    to_date: &str,
    query: &str,
    target_path: &str,
) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(att) = &guard.attlog else {
        return ffi::ActionResult {
            ok: false,
            message: "Load an attendance log file before exporting CSV.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    let report = analyze_dtr(
        att,
        parse_optional_date(from_date),
        parse_optional_date(to_date),
        query,
        false,
    );
    match export_dtr_raw_csv(&report.filtered_punches, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} raw punch record(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rust_export_dtr_daily_xlsx(
    from_date: &str,
    to_date: &str,
    query: &str,
    issues_only: bool,
    auto_half_day: bool,
    weekend_as_ot: bool,
    auto_extra_punch_ot: bool,
    target_path: &str,
) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(att) = &guard.attlog else {
        return ffi::ActionResult {
            ok: false,
            message: "Load an attendance log file before exporting Excel.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    let rules = DtrRules {
        auto_half_day,
        weekend_as_ot,
        auto_extra_punch_ot,
    };
    let report = analyze_dtr_with_rules(
        att,
        parse_optional_date(from_date),
        parse_optional_date(to_date),
        query,
        issues_only,
        rules,
    );
    match export_dtr_daily_xlsx(&report.daily_rows, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} daily DTR row(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_dtr_raw_xlsx(
    from_date: &str,
    to_date: &str,
    query: &str,
    target_path: &str,
) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(att) = &guard.attlog else {
        return ffi::ActionResult {
            ok: false,
            message: "Load an attendance log file before exporting Excel.".to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    let report = analyze_dtr(
        att,
        parse_optional_date(from_date),
        parse_optional_date(to_date),
        query,
        false,
    );
    match export_dtr_raw_xlsx(&report.filtered_punches, Path::new(target_path)) {
        Ok(count) => ffi::ActionResult {
            ok: true,
            message: format!("Exported {count} raw punch record(s) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

#[allow(clippy::too_many_arguments)]
pub fn rust_export_dpwh_dtr_folder(
    from_date: &str,
    to_date: &str,
    query: &str,
    issues_only: bool,
    auto_half_day: bool,
    weekend_as_ot: bool,
    auto_extra_punch_ot: bool,
    target_dir: &str,
) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(att) = &guard.attlog else {
        return ffi::ActionResult {
            ok: false,
            message: "Load an attendance log file before exporting DPWH DTR files."
                .to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };
    let rules = DtrRules {
        auto_half_day,
        weekend_as_ot,
        auto_extra_punch_ot,
    };
    let report = analyze_dtr_with_rules(
        att,
        parse_optional_date(from_date),
        parse_optional_date(to_date),
        query,
        issues_only,
        rules,
    );
    match export_dpwh_dtr_folder(&report.daily_rows, Path::new(target_dir)) {
        Ok(res) => {
            let month_note = if res.month_count > 1 {
                format!(" across {} months", res.month_count)
            } else {
                String::new()
            };
            ffi::ActionResult {
                ok: true,
                message: format!(
                    "Exported {} DPWH DTR file{} for {} employee{}{month_note} into {target_dir}.",
                    res.file_count,
                    if res.file_count == 1 { "" } else { "s" },
                    res.employee_count,
                    if res.employee_count == 1 { "" } else { "s" },
                ),
                backup_path: String::new(),
                saved_path: target_dir.to_string(),
            }
        }
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_export_dpwh_template_xls(target_path: &str) -> ffi::ActionResult {
    match export_dpwh_template_xls(Path::new(target_path)) {
        Ok(bytes) => ffi::ActionResult {
            ok: true,
            message: format!("Saved embedded DPWH blank DTR template ({bytes} bytes) to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

pub fn rust_get_config_snapshot() -> ffi::ConfigSnapshot {
    let guard = session().lock().expect("session lock");
    let Some(backup) = &guard.backup else {
        return ffi::ConfigSnapshot {
            view_state: "empty".to_string(),
            summary_text: "No USB drive loaded".to_string(),
            device_serial: String::new(),
            backup_format: String::new(),
            backup_timestamp: String::new(),
            backup_status: String::new(),
            capacity_lines: Vec::new(),
            role_lines: Vec::new(),
            pass_count: 0,
            warning_count: 0,
            error_count: 0,
            checks: Vec::new(),
        };
    };

    let report = evaluate_config(backup, guard.attlog.as_ref(), guard.preflight.as_ref());

    let log_line = match report.capacity.log_count {
        Some(n) => format!("Attendance logs: {n} / {}", report.capacity.log_max),
        None => format!(
            "Attendance logs: Not loaded (limit {})",
            report.capacity.log_max
        ),
    };
    let capacity_lines = vec![
        format!("Users in employee file: {}", report.capacity.user_count),
        format!(
            "Fingerprints: {} / {}",
            report.capacity.fp_count, report.capacity.fp_max
        ),
        format!(
            "Enrolled faces: {} / {}",
            report.capacity.face_users, report.capacity.face_max
        ),
        format!(
            "RFID cards: {} / {}",
            report.capacity.card_count, report.capacity.card_max
        ),
        log_line,
    ];

    let mut role_lines = vec![
        format!("Employees (User Mode): {}", report.roles.employees),
        format!("Super Admins: {}", report.roles.super_admins),
        format!("Unnamed accounts: {}", report.roles.unnamed_count),
        format!(
            "Non-default groups: {}  |  Custom time zones: {}",
            report.roles.non_default_group_count, report.roles.custom_timezone_count
        ),
    ];
    if report.roles.other_roles > 0 {
        role_lines.insert(2, format!("Other role codes: {}", report.roles.other_roles));
    }

    let checks: Vec<ffi::ConfigCheckView> = report
        .checks
        .into_iter()
        .map(|c| ffi::ConfigCheckView {
            severity: match c.severity {
                ConfigSeverity::Pass => "pass".to_string(),
                ConfigSeverity::Warning => "warning".to_string(),
                ConfigSeverity::Error => "error".to_string(),
            },
            category: c.category,
            code: c.code,
            title: c.title,
            detail: c.detail,
        })
        .collect();

    let summary_text = format!(
        "{} passed | {} warning{} | {} error{}",
        report.pass_count,
        report.warning_count,
        if report.warning_count == 1 { "" } else { "s" },
        report.error_count,
        if report.error_count == 1 { "" } else { "s" }
    );

    let backup_status = if report.backup_present {
        format!(
            "{} ({})",
            if report.backup_format.is_empty() {
                "Present"
            } else {
                report.backup_format.as_str()
            },
            if report.backup_timestamp.is_empty() {
                "no timestamp"
            } else {
                report.backup_timestamp.as_str()
            }
        )
    } else {
        "Not found on drive".to_string()
    };

    ffi::ConfigSnapshot {
        view_state: "loaded".to_string(),
        summary_text,
        device_serial: if report.device_serial.is_empty() {
            "Not recorded".to_string()
        } else {
            report.device_serial
        },
        backup_format: report.backup_format,
        backup_timestamp: report.backup_timestamp,
        backup_status,
        capacity_lines,
        role_lines,
        pass_count: report.pass_count,
        warning_count: report.warning_count,
        error_count: report.error_count,
        checks,
    }
}

pub fn rust_export_diagnostic_report(target_path: &str) -> ffi::ActionResult {
    let guard = session().lock().expect("session lock");
    let Some(backup) = &guard.backup else {
        return ffi::ActionResult {
            ok: false,
            message: "Load a USB drive or folder before exporting a diagnostic report."
                .to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        };
    };

    let report = evaluate_config(backup, guard.attlog.as_ref(), guard.preflight.as_ref());
    let folder = backup.folder.to_string_lossy();
    match export_diagnostic_report(&report, &folder, Path::new(target_path)) {
        Ok(()) => ffi::ActionResult {
            ok: true,
            message: format!("Saved diagnostic report to {target_path}."),
            backup_path: String::new(),
            saved_path: target_path.to_string(),
        },
        Err(err) => ffi::ActionResult {
            ok: false,
            message: err.to_string(),
            backup_path: String::new(),
            saved_path: String::new(),
        },
    }
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 2 && args[1] == "--verify-ui" {
        VERIFY_UI_MODE.store(true, Ordering::Relaxed);
        let out_dir = args
            .get(2)
            .cloned()
            .unwrap_or_else(|| "target/ui_verify".to_string());
        let initial_folder = args
            .get(3)
            .cloned()
            .unwrap_or_else(|| {
                let cwd = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());
                if bk100_env::filesystem::find_file_case_insensitive(&cwd, "user.dat").is_some() {
                    cwd.to_string_lossy().to_string()
                } else {
                    cwd.join("fixtures").to_string_lossy().to_string()
                }
            });
        let code = ffi::verify_qt_ui(&initial_folder, &out_dir);
        return std::process::ExitCode::from(code as u8);
    }

    let initial_folder = if let Some(arg) = args.get(1) {
        arg.clone()
    } else {
        let cwd = std::env::current_dir().unwrap_or_else(|_| Path::new(".").to_path_buf());
        if bk100_env::filesystem::find_file_case_insensitive(&cwd, "user.dat").is_some() {
            cwd.to_string_lossy().to_string()
        } else {
            let drives = detect_usb_drives();
            drives
                .into_iter()
                .find(|d| d.has_user_dat)
                .map(|d| d.path.to_string_lossy().to_string())
                .unwrap_or_default()
        }
    };

    let code = ffi::run_qt_app(&initial_folder);
    std::process::ExitCode::from(code as u8)
}
