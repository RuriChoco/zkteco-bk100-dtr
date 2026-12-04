//! Device configuration, capacity headroom, role coverage, and health checks for BK100 Pro.

use std::fs;
use std::path::Path;

use bk100_env::permissions::EnvSeverity;
use bk100_env::EnvPreflightReport;
use chrono::{Local, NaiveDateTime};

use crate::attlog::AttlogDataset;
use crate::session::UsbBackupData;
use crate::validator::{validate_backup, Severity};
use crate::CoreError;

pub const BK100_MAX_FINGERPRINTS: usize = 3_000;
pub const BK100_MAX_FACES: usize = 800;
pub const BK100_MAX_CARDS: usize = 1_000;
pub const BK100_MAX_LOGS: usize = 250_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigSeverity {
    Pass,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigCheckItem {
    pub severity: ConfigSeverity,
    pub category: String,
    pub code: String,
    pub title: String,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacitySummary {
    pub user_count: usize,
    pub fp_count: usize,
    pub fp_max: usize,
    pub face_users: usize,
    pub face_max: usize,
    pub card_count: usize,
    pub card_max: usize,
    pub log_count: Option<usize>,
    pub log_max: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoleSummary {
    pub employees: usize,
    pub enrollers: usize,
    pub admins: usize,
    pub super_admins: usize,
    pub custom_roles: usize,
    pub unnamed_count: usize,
    pub non_default_group_count: usize,
    pub custom_timezone_count: usize,
}

#[derive(Debug, Clone)]
pub struct ConfigReport {
    pub device_serial: String,
    pub backup_format: String,
    pub backup_timestamp: String,
    pub backup_present: bool,
    pub capacity: CapacitySummary,
    pub roles: RoleSummary,
    pub checks: Vec<ConfigCheckItem>,
    pub pass_count: usize,
    pub warning_count: usize,
    pub error_count: usize,
}

/// Evaluate BK100 Pro configuration, backup integrity, capacity, and role policies.
pub fn evaluate_config(
    backup: &UsbBackupData,
    attlog: Option<&AttlogDataset>,
    preflight: Option<&EnvPreflightReport>,
) -> ConfigReport {
    let mut checks = Vec::new();

    // 1. Device backup metadata and archive integrity
    let (device_serial, backup_format, backup_timestamp, backup_present) =
        if let Some(meta) = &backup.backup_meta {
            let valid_header = meta.format_version.starts_with("ZK format")
                && meta.inner_label == "backupdata.dat"
                && meta.payload_bytes > 0;
            if valid_header {
                checks.push(ConfigCheckItem {
                    severity: ConfigSeverity::Pass,
                    category: "Backup".to_string(),
                    code: "BACKUP_ARCHIVE_OK".to_string(),
                    title: "Full device backup header verified".to_string(),
                    detail: format!(
                        "Serial {}, format {}, payload {} bytes ({}).",
                        non_empty_or(&meta.device_serial, "Unknown"),
                        meta.format_version,
                        meta.payload_bytes,
                        non_empty_or(&meta.timestamp, "no timestamp")
                    ),
                });
            } else {
                checks.push(ConfigCheckItem {
                    severity: ConfigSeverity::Warning,
                    category: "Backup".to_string(),
                    code: "BACKUP_HEADER_UNUSUAL".to_string(),
                    title: "Full backup file looks incomplete".to_string(),
                    detail: format!(
                        "Expected ZK format header with backupdata.dat payload; found format '{}', label '{}', {} bytes.",
                        meta.format_version, meta.inner_label, meta.payload_bytes
                    ),
                });
            }

            if let Ok(ts) = NaiveDateTime::parse_from_str(&meta.timestamp, "%Y-%m-%dT%H:%M:%S") {
                let age_days = (Local::now().naive_local() - ts).num_days();
                if age_days > 30 {
                    checks.push(ConfigCheckItem {
                        severity: ConfigSeverity::Warning,
                        category: "Backup".to_string(),
                        code: "BACKUP_STALE".to_string(),
                        title: "Full device backup is over 30 days old".to_string(),
                        detail: format!(
                            "Last backup was recorded on {} ({age_days} days ago). Run Backup Data on the BK100 Pro to refresh it.",
                            meta.timestamp
                        ),
                    });
                }
            }

            (
                meta.device_serial.clone(),
                meta.format_version.clone(),
                meta.timestamp.clone(),
                true,
            )
        } else {
            checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Backup".to_string(),
                code: "NO_FULL_BACKUP".to_string(),
                title: "No full device backup found".to_string(),
                detail: "No backup/backupdata.dat file found on this drive. Run Backup Data on the BK100 Pro to keep a restore point.".to_string(),
            });
            (String::new(), String::new(), String::new(), false)
        };

    // 2. Cross-file consistency and biometric linkage
    if backup.warnings.is_empty() {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Pass,
            category: "Files".to_string(),
            code: "FILE_ALIGNMENT_OK".to_string(),
            title: "Employee and biometric file sizes align cleanly".to_string(),
            detail: format!(
                "Loaded {} employee record(s), {} fingerprint template(s), and {} face profile(s) with no trailing byte errors.",
                backup.users.len(),
                backup.total_fingerprints(),
                backup.enrolled_face_users()
            ),
        });
    } else {
        for warn in &backup.warnings {
            checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Files".to_string(),
                code: "FILE_WARNING".to_string(),
                title: "Data file format warning".to_string(),
                detail: warn.clone(),
            });
        }
    }

    if backup.files_found.contains_key("template.fp10") {
        match backup.fp10_1_matches {
            Some(true) => checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Pass,
                category: "Files".to_string(),
                code: "FP_MIRROR_OK".to_string(),
                title: "Fingerprint mirror file verified".to_string(),
                detail: "template.fp10 and template.fp10.1 match byte-for-byte.".to_string(),
            }),
            Some(false) => checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Files".to_string(),
                code: "FP_MIRROR_MISMATCH".to_string(),
                title: "Fingerprint mirror file differs".to_string(),
                detail: "template.fp10 and template.fp10.1 do not match. Re-download User Data from the BK100 Pro.".to_string(),
            }),
            None => checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Files".to_string(),
                code: "FP_MIRROR_MISSING".to_string(),
                title: "Secondary fingerprint mirror file missing".to_string(),
                detail: "template.fp10 is present without template.fp10.1. Re-download User Data if restoring to another unit.".to_string(),
            }),
        }
    }

    let db_findings = validate_backup(backup);
    let db_errors: Vec<String> = db_findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.message.clone())
        .collect();
    let orphan_warnings: Vec<String> = db_findings
        .iter()
        .filter(|f| f.code == "ORPHAN_FINGERPRINT" || f.code == "ORPHAN_FACE")
        .map(|f| f.message.clone())
        .collect();

    if !db_errors.is_empty() {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Error,
            category: "Database".to_string(),
            code: "DB_CONFLICTS".to_string(),
            title: format!("{} employee record conflict(s) found", db_errors.len()),
            detail: db_errors.join(" "),
        });
    }
    if orphan_warnings.is_empty() {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Pass,
            category: "Database".to_string(),
            code: "BIOMETRIC_LINKS_OK".to_string(),
            title: "All fingerprint and face templates link to valid employees".to_string(),
            detail: "Every enrolled fingerprint and face slot matches an employee in user.dat.".to_string(),
        });
    } else {
        for msg in orphan_warnings {
            checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Database".to_string(),
                code: "ORPHAN_BIOMETRIC".to_string(),
                title: "Unlinked biometric template on drive".to_string(),
                detail: msg,
            });
        }
    }

    if let Some(pre) = preflight {
        for c in &pre.checks {
            match c.severity {
                EnvSeverity::Error => checks.push(ConfigCheckItem {
                    severity: ConfigSeverity::Error,
                    category: "USB Environment".to_string(),
                    code: c.code.clone(),
                    title: "USB storage error".to_string(),
                    detail: c.message.clone(),
                }),
                EnvSeverity::Warning => checks.push(ConfigCheckItem {
                    severity: ConfigSeverity::Warning,
                    category: "USB Environment".to_string(),
                    code: c.code.clone(),
                    title: "USB storage warning".to_string(),
                    detail: c.message.clone(),
                }),
                EnvSeverity::Pass => {}
            }
        }
    }

    // 3. Capacity headroom checks against BK100 Pro hardware limits
    let fp_count = backup.total_fingerprints();
    let face_users = backup.enrolled_face_users();
    let card_count = backup.users.iter().filter(|u| u.card != 0).count();
    let log_count = attlog.map(|a| a.punches.len());

    let capacity = CapacitySummary {
        user_count: backup.users.len(),
        fp_count,
        fp_max: BK100_MAX_FINGERPRINTS,
        face_users,
        face_max: BK100_MAX_FACES,
        card_count,
        card_max: BK100_MAX_CARDS,
        log_count,
        log_max: BK100_MAX_LOGS,
    };

    check_capacity(&mut checks, "Fingerprint templates", fp_count, BK100_MAX_FINGERPRINTS, "CAP_FP");
    check_capacity(&mut checks, "Enrolled face profiles", face_users, BK100_MAX_FACES, "CAP_FACE");
    check_capacity(&mut checks, "RFID card assignments", card_count, BK100_MAX_CARDS, "CAP_CARD");
    if let Some(logs) = log_count {
        check_capacity(&mut checks, "Attendance log records", logs, BK100_MAX_LOGS, "CAP_LOGS");
    }

    // 4. Admin coverage and unnamed employee checks
    let mut employees = 0usize;
    let mut enrollers = 0usize;
    let mut admins = 0usize;
    let mut super_admins = 0usize;
    let mut custom_roles = 0usize;
    let mut unnamed_ids = Vec::new();
    let mut non_default_group_ids = Vec::new();
    let mut custom_tz_ids = Vec::new();

    for user in &backup.users {
        match user.privilege {
            0 => employees += 1,
            2 => enrollers += 1,
            6 => admins += 1,
            14 => super_admins += 1,
            _ => custom_roles += 1,
        }
        if user.name.trim().is_empty() {
            unnamed_ids.push(user.user_id.clone());
        }
        if user.group != 1 {
            non_default_group_ids.push(format!("{} (group {})", user.user_id, user.group));
        }
        if user.timezones != [0, 0, 0, 0] {
            custom_tz_ids.push(user.user_id.clone());
        }
    }

    let roles = RoleSummary {
        employees,
        enrollers,
        admins,
        super_admins,
        custom_roles,
        unnamed_count: unnamed_ids.len(),
        non_default_group_count: non_default_group_ids.len(),
        custom_timezone_count: custom_tz_ids.len(),
    };

    let total_admins = admins + super_admins;
    if total_admins == 0 {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Warning,
            category: "Security".to_string(),
            code: "NO_ADMIN_ACCOUNT".to_string(),
            title: "No Admin or Super Admin assigned".to_string(),
            detail: "Anyone can open the BK100 Pro settings menu until at least one Admin or Super Admin account is assigned.".to_string(),
        });
    } else if total_admins > 5 {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Warning,
            category: "Security".to_string(),
            code: "MANY_ADMINS".to_string(),
            title: format!("{total_admins} admin accounts configured"),
            detail: "More than 5 users have Admin or Super Admin access. Limit menu privileges to authorized HR or IT staff.".to_string(),
        });
    } else {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Pass,
            category: "Security".to_string(),
            code: "ADMIN_COVERAGE_OK".to_string(),
            title: "Admin coverage configured".to_string(),
            detail: format!("{total_admins} admin/super-admin account(s) protect the device menu."),
        });
    }

    if !unnamed_ids.is_empty() {
        let preview = summarize_list(&unnamed_ids, 5);
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Warning,
            category: "Directory".to_string(),
            code: "UNNAMED_EMPLOYEES".to_string(),
            title: format!("{} employee(s) have no name set", unnamed_ids.len()),
            detail: format!(
                "Employee ID(s) without names: {preview}. Add names in the Employees tab for clearer DTR reports."
            ),
        });
    }

    // 5. Access group & timezone schedule checks
    if non_default_group_ids.is_empty() && custom_tz_ids.is_empty() {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Pass,
            category: "Schedules".to_string(),
            code: "GROUPS_AND_TZ_STANDARD".to_string(),
            title: "All employees use standard Group 1 and default time zones".to_string(),
            detail: "No unexpected access-control group or time-zone overrides detected.".to_string(),
        });
    } else {
        if !non_default_group_ids.is_empty() {
            checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Schedules".to_string(),
                code: "NON_DEFAULT_GROUP".to_string(),
                title: format!(
                    "{} employee(s) assigned outside Group 1",
                    non_default_group_ids.len()
                ),
                detail: format!(
                    "Employees with non-default groups: {}. Confirm this is intentional.",
                    summarize_list(&non_default_group_ids, 5)
                ),
            });
        }
        if !custom_tz_ids.is_empty() {
            checks.push(ConfigCheckItem {
                severity: ConfigSeverity::Warning,
                category: "Schedules".to_string(),
                code: "CUSTOM_TIMEZONES".to_string(),
                title: format!(
                    "{} employee(s) have custom TimeZone slots",
                    custom_tz_ids.len()
                ),
                detail: format!(
                    "Employee IDs with non-zero TimeZone bytes: {}.",
                    summarize_list(&custom_tz_ids, 5)
                ),
            });
        }
    }

    let pass_count = checks
        .iter()
        .filter(|c| c.severity == ConfigSeverity::Pass)
        .count();
    let warning_count = checks
        .iter()
        .filter(|c| c.severity == ConfigSeverity::Warning)
        .count();
    let error_count = checks
        .iter()
        .filter(|c| c.severity == ConfigSeverity::Error)
        .count();

    ConfigReport {
        device_serial,
        backup_format,
        backup_timestamp,
        backup_present,
        capacity,
        roles,
        checks,
        pass_count,
        warning_count,
        error_count,
    }
}

fn check_capacity(
    checks: &mut Vec<ConfigCheckItem>,
    label: &str,
    used: usize,
    max: usize,
    code: &str,
) {
    let pct = if max > 0 { (used * 100) / max } else { 0 };
    if pct >= 95 {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Error,
            category: "Capacity".to_string(),
            code: code.to_string(),
            title: format!("{label} nearly full ({used} / {max})"),
            detail: format!("{label} reached {pct}% of BK100 Pro capacity. Archive or remove old records."),
        });
    } else if pct >= 80 {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Warning,
            category: "Capacity".to_string(),
            code: code.to_string(),
            title: format!("{label} approaching capacity ({used} / {max})"),
            detail: format!("{label} is at {pct}% of BK100 Pro capacity."),
        });
    } else {
        checks.push(ConfigCheckItem {
            severity: ConfigSeverity::Pass,
            category: "Capacity".to_string(),
            code: code.to_string(),
            title: format!("{label} within capacity ({used} / {max})"),
            detail: format!("Using {pct}% of BK100 Pro hardware limit."),
        });
    }
}

fn summarize_list(items: &[String], max_items: usize) -> String {
    if items.len() <= max_items {
        return items.join(", ");
    }
    let head = items[..max_items].join(", ");
    format!("{head}, and {} more", items.len() - max_items)
}

fn non_empty_or<'a>(s: &'a str, fallback: &'a str) -> &'a str {
    if s.trim().is_empty() {
        fallback
    } else {
        s
    }
}

/// Format a plain-text IT support diagnostic summary.
pub fn format_diagnostic_report(report: &ConfigReport, folder_path: &str) -> String {
    let mut out = String::new();
    out.push_str("ZKTeco BK100Pro for DPWH R-IX - Device Diagnostic Summary\n");
    out.push_str(&format!(
        "Generated: {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    out.push_str(&format!("Source Folder: {}\n", non_empty_or(folder_path, "(none)")));
    out.push_str(&format!(
        "Device Serial: {}\n",
        non_empty_or(&report.device_serial, "Not recorded")
    ));
    out.push_str(&format!(
        "Backup Archive: {} ({})\n\n",
        if report.backup_present {
            non_empty_or(&report.backup_format, "Present")
        } else {
            "Not present"
        },
        non_empty_or(&report.backup_timestamp, "no timestamp")
    ));

    out.push_str("Hardware Capacity:\n");
    out.push_str(&format!("  Users in user.dat: {}\n", report.capacity.user_count));
    out.push_str(&format!(
        "  Fingerprints: {} / {}\n",
        report.capacity.fp_count, report.capacity.fp_max
    ));
    out.push_str(&format!(
        "  Enrolled Faces: {} / {}\n",
        report.capacity.face_users, report.capacity.face_max
    ));
    out.push_str(&format!(
        "  RFID Cards: {} / {}\n",
        report.capacity.card_count, report.capacity.card_max
    ));
    match report.capacity.log_count {
        Some(n) => out.push_str(&format!(
            "  Loaded Attendance Punches: {n} / {}\n\n",
            report.capacity.log_max
        )),
        None => out.push_str(&format!(
            "  Loaded Attendance Punches: Not loaded (limit {})\n\n",
            report.capacity.log_max
        )),
    }

    out.push_str("Account Roles and Schedules:\n");
    out.push_str(&format!(
        "  Employees: {}, Enrollers: {}, Admins: {}, Super Admins: {}, Custom: {}\n",
        report.roles.employees,
        report.roles.enrollers,
        report.roles.admins,
        report.roles.super_admins,
        report.roles.custom_roles
    ));
    out.push_str(&format!(
        "  Unnamed accounts: {}, Non-default groups: {}, Custom timezones: {}\n\n",
        report.roles.unnamed_count,
        report.roles.non_default_group_count,
        report.roles.custom_timezone_count
    ));

    out.push_str(&format!(
        "Configuration Checks ({} pass, {} warning, {} error):\n",
        report.pass_count, report.warning_count, report.error_count
    ));
    for item in &report.checks {
        let tag = match item.severity {
            ConfigSeverity::Pass => "PASS",
            ConfigSeverity::Warning => "WARNING",
            ConfigSeverity::Error => "ERROR",
        };
        out.push_str(&format!(
            "  [{tag}] [{}] {}: {}\n",
            item.category, item.title, item.detail
        ));
    }

    out
}

/// Write the plain-text diagnostic summary to `target`.
pub fn export_diagnostic_report(
    report: &ConfigReport,
    folder_path: &str,
    target: &Path,
) -> Result<(), CoreError> {
    let text = format_diagnostic_report(report, folder_path);
    fs::write(target, text).map_err(|e| {
        CoreError::Io(format!(
            "Could not write diagnostic report '{}': {e}.",
            target.display()
        ))
    })
}
