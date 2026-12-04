//! ZKTeco BK100 Pro USB attendance log (attlog.dat) parser, DTR checker, and CSV exporter.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use bk100_env::encoding::{decode_text_lossy, normalize_line_endings};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

use crate::user_dat::UserRecord;
use crate::CoreError;

const RAPID_DUPLICATE_SECS: i64 = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PunchRecord {
    pub line_number: usize,
    pub employee_id: String,
    pub employee_name: String,
    pub is_unknown_employee: bool,
    pub timestamp: NaiveDateTime,
    pub device_id: u16,
    pub punch_state: u8,
    pub verify_mode: u8,
    pub work_code: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DtrIssueSeverity {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtrIssue {
    pub severity: DtrIssueSeverity,
    pub code: String,
    pub date: String,
    pub employee_id: String,
    pub employee_name: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyDtrRow {
    pub date: String,
    pub employee_id: String,
    pub employee_name: String,
    pub am_in: String,
    pub am_out: String,
    pub pm_in: String,
    pub pm_out: String,
    pub ot_in: String,
    pub ot_out: String,
    pub total_hours: String,
    pub punch_count: usize,
    pub status: String,
    pub has_issue: bool,
}

#[derive(Debug, Clone)]
pub struct AttlogDataset {
    pub source_path: PathBuf,
    pub punches: Vec<PunchRecord>,
    pub parse_warnings: Vec<String>,
    pub min_date: Option<NaiveDate>,
    pub max_date: Option<NaiveDate>,
}

#[derive(Debug, Clone)]
pub struct DtrReport {
    pub filtered_punches: Vec<PunchRecord>,
    pub daily_rows: Vec<DailyDtrRow>,
    pub issues: Vec<DtrIssue>,
}

impl AttlogDataset {
    /// Re-resolve employee names from the current roster after edits in the Employees tab.
    pub fn rejoin_users(&mut self, users: &[UserRecord]) {
        let map = build_user_name_map(users);
        for punch in &mut self.punches {
            let (name, unknown) = resolve_employee(&map, &punch.employee_id);
            punch.employee_name = name;
            punch.is_unknown_employee = unknown;
        }
    }
}

pub fn punch_state_label(code: u8) -> &'static str {
    match code {
        0 => "Check-In",
        1 => "Check-Out",
        2 => "Break-Out",
        3 => "Break-In",
        4 => "OT-In",
        5 => "OT-Out",
        _ => "Other",
    }
}

pub fn verify_mode_label(code: u8) -> &'static str {
    match code {
        0 => "Auto/Passcode",
        1 => "Fingerprint",
        2 | 4 => "Passcode",
        3 => "RFID Card",
        15 => "Face",
        _ => "Other",
    }
}

fn build_user_name_map(users: &[UserRecord]) -> HashMap<String, String> {
    users
        .iter()
        .map(|u| {
            let name = if u.name.trim().is_empty() {
                "No name set".to_string()
            } else {
                u.name.clone()
            };
            (u.user_id.trim().to_string(), name)
        })
        .collect()
}

fn resolve_employee(map: &HashMap<String, String>, employee_id: &str) -> (String, bool) {
    match map.get(employee_id) {
        Some(name) => (name.clone(), false),
        None => ("Unknown employee".to_string(), true),
    }
}

/// Parse a ZKTeco attlog file (supporting combined or split date/time TSV variants).
pub fn parse_attlog_file(path: &Path, users: &[UserRecord]) -> Result<AttlogDataset, CoreError> {
    let raw = fs::read(path).map_err(|e| {
        CoreError::Io(format!(
            "Could not read attendance file '{}': {e}.",
            path.display()
        ))
    })?;

    let (decoded, used_latin1) = decode_text_lossy(&raw);
    let normalized = normalize_line_endings(&decoded);
    let name_map = build_user_name_map(users);

    let mut punches = Vec::new();
    let mut parse_warnings = Vec::new();
    if used_latin1 {
        parse_warnings.push(
            "Attendance file used non-UTF-8 encoding and was decoded with Latin-1 fallback."
                .to_string(),
        );
    }

    for (idx, line) in normalized.lines().enumerate() {
        let line_number = idx + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let cols: Vec<&str> = line.split('\t').map(str::trim).collect();
        match parse_attlog_line(line_number, &cols, &name_map) {
            Ok(punch) => punches.push(punch),
            Err(reason) => parse_warnings.push(format!("Line {line_number}: {reason}")),
        }
    }

    punches.sort_by(|a, b| {
        a.timestamp
            .cmp(&b.timestamp)
            .then_with(|| a.employee_id.cmp(&b.employee_id))
            .then_with(|| a.line_number.cmp(&b.line_number))
    });

    let min_date = punches.first().map(|p| p.timestamp.date());
    let max_date = punches.last().map(|p| p.timestamp.date());

    Ok(AttlogDataset {
        source_path: path.to_path_buf(),
        punches,
        parse_warnings,
        min_date,
        max_date,
    })
}

fn parse_attlog_line(
    line_number: usize,
    cols: &[&str],
    name_map: &HashMap<String, String>,
) -> Result<PunchRecord, String> {
    if cols.len() < 4 {
        return Err(format!(
            "Expected at least 4 tab-separated columns, found {}.",
            cols.len()
        ));
    }

    let employee_id = cols[0].trim();
    if employee_id.is_empty() {
        return Err("Missing Employee ID in first column.".to_string());
    }

    // Detect combined "YYYY-MM-DD HH:MM:SS" in col 1 vs split date + time in cols 1 & 2.
    let (timestamp, rest_idx) = if let Ok(ts) = parse_datetime(cols[1]) {
        (ts, 2usize)
    } else if cols.len() >= 5 {
        let combined = format!("{} {}", cols[1], cols[2]);
        let ts = parse_datetime(&combined)
            .map_err(|_| format!("Unrecognized punch timestamp '{} {}'.", cols[1], cols[2]))?;
        (ts, 3usize)
    } else {
        return Err(format!("Unrecognized punch timestamp '{}'.", cols[1]));
    };

    let rem = &cols[rest_idx..];
    let (device_id, punch_state, verify_mode, work_code) = match rem.len() {
        4 => {
            // Variant A: [device_id, state, verify, work_code]
            let dev = rem[0].parse::<u16>().unwrap_or(1);
            let st = rem[1].parse::<u8>().unwrap_or(0);
            let ver = rem[2].parse::<u8>().unwrap_or(0);
            let wc = rem[3].parse::<u16>().unwrap_or(0);
            (dev, st, ver, wc)
        }
        3 => {
            // Variant B/C: [state, verify, work_code]
            let st = rem[0].parse::<u8>().unwrap_or(0);
            let ver = rem[1].parse::<u8>().unwrap_or(0);
            let wc = rem[2].parse::<u16>().unwrap_or(0);
            (1, st, ver, wc)
        }
        2 => {
            // Compact 4-column variant: [state, verify]
            let st = rem[0].parse::<u8>().unwrap_or(0);
            let ver = rem[1].parse::<u8>().unwrap_or(0);
            (1, st, ver, 0)
        }
        _ => {
            return Err(format!(
                "Unexpected column count ({} columns) after timestamp.",
                cols.len()
            ));
        }
    };

    let (employee_name, is_unknown_employee) = resolve_employee(name_map, employee_id);

    Ok(PunchRecord {
        line_number,
        employee_id: employee_id.to_string(),
        employee_name,
        is_unknown_employee,
        timestamp,
        device_id,
        punch_state,
        verify_mode,
        work_code,
    })
}

fn parse_datetime(raw: &str) -> Result<NaiveDateTime, ()> {
    let trimmed = raw.trim();
    for fmt in ["%Y-%m-%d %H:%M:%S", "%Y/%m/%d %H:%M:%S", "%Y-%m-%d %H:%M"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return Ok(dt);
        }
    }
    Err(())
}

/// Filter punches, check DTR pairing and tap anomalies, and build daily summary rows.
pub fn analyze_dtr(
    dataset: &AttlogDataset,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    employee_query: &str,
    issues_only: bool,
) -> DtrReport {
    let query = employee_query.trim().to_ascii_lowercase();

    let filtered_punches: Vec<PunchRecord> = dataset
        .punches
        .iter()
        .filter(|p| {
            let d = p.timestamp.date();
            if let Some(min_d) = from {
                if d < min_d {
                    return false;
                }
            }
            if let Some(max_d) = to {
                if d > max_d {
                    return false;
                }
            }
            if !query.is_empty() {
                let id_match = p.employee_id.to_ascii_lowercase().contains(&query);
                let name_match = p.employee_name.to_ascii_lowercase().contains(&query);
                if !id_match && !name_match {
                    return false;
                }
            }
            true
        })
        .cloned()
        .collect();

    let mut groups: BTreeMap<(NaiveDate, String), Vec<&PunchRecord>> = BTreeMap::new();
    for punch in &filtered_punches {
        groups
            .entry((punch.timestamp.date(), punch.employee_id.clone()))
            .or_default()
            .push(punch);
    }

    let mut issues = Vec::new();
    for warn in &dataset.parse_warnings {
        issues.push(DtrIssue {
            severity: DtrIssueSeverity::Warning,
            code: "PARSE_WARNING".to_string(),
            date: String::new(),
            employee_id: String::new(),
            employee_name: String::new(),
            message: warn.clone(),
        });
    }

    let mut daily_rows = Vec::new();

    for ((date, emp_id), day_punches) in groups {
        let date_str = date.format("%Y-%m-%d").to_string();
        let emp_name = day_punches[0].employee_name.clone();
        let is_unknown = day_punches[0].is_unknown_employee;
        let mut status_tags: Vec<&'static str> = Vec::new();

        if is_unknown {
            status_tags.push("Unknown ID");
            issues.push(DtrIssue {
                severity: DtrIssueSeverity::Warning,
                code: "UNMAPPED_EMPLOYEE".to_string(),
                date: date_str.clone(),
                employee_id: emp_id.clone(),
                employee_name: emp_name.clone(),
                message: format!(
                    "{date_str}: Employee ID '{emp_id}' punched on the DTR but is not in user.dat."
                ),
            });
        }

        let year = date.format("%Y").to_string().parse::<i32>().unwrap_or(0);
        if !(2020..=2035).contains(&year) {
            status_tags.push("Check device clock");
            issues.push(DtrIssue {
                severity: DtrIssueSeverity::Warning,
                code: "INVALID_YEAR".to_string(),
                date: date_str.clone(),
                employee_id: emp_id.clone(),
                employee_name: emp_name.clone(),
                message: format!(
                    "{date_str}: Year {year} looks out of range for Employee ID '{emp_id}'. Check the BK100 Pro clock and date."
                ),
            });
        }

        // Collapse accidental double-taps within 2 minutes before pairing Time In / Time Out.
        let mut clean_punches: Vec<&PunchRecord> = Vec::new();
        for p in &day_punches {
            if let Some(prev) = clean_punches.last() {
                let gap = (p.timestamp - prev.timestamp).num_seconds();
                if gap <= RAPID_DUPLICATE_SECS {
                    if !status_tags.contains(&"Duplicate tap") {
                        status_tags.push("Duplicate tap");
                    }
                    issues.push(DtrIssue {
                        severity: DtrIssueSeverity::Warning,
                        code: "DUPLICATE_PUNCH".to_string(),
                        date: date_str.clone(),
                        employee_id: emp_id.clone(),
                        employee_name: emp_name.clone(),
                        message: format!(
                            "{date_str}: Employee ID '{emp_id}' ({emp_name}) punched twice within {gap}s ({} and {}).",
                            prev.timestamp.format("%H:%M:%S"),
                            p.timestamp.format("%H:%M:%S")
                        ),
                    });
                    continue;
                }
            }
            clean_punches.push(p);
        }

        let slots = assign_daily_slots(&clean_punches);

        if slots.has_missing_pair {
            status_tags.push("Missing IN/OUT");
            issues.push(DtrIssue {
                severity: DtrIssueSeverity::Warning,
                code: "MISSING_PAIR".to_string(),
                date: date_str.clone(),
                employee_id: emp_id.clone(),
                employee_name: emp_name.clone(),
                message: format!(
                    "{date_str}: Employee ID '{emp_id}' ({emp_name}) has {} punch(es) after removing rapid duplicates. Missing Time Out or Time In.",
                    clean_punches.len()
                ),
            });
        }

        let has_issue = !status_tags.is_empty();
        let status = if status_tags.is_empty() {
            "Complete".to_string()
        } else {
            format!("[Warning] {}", status_tags.join(", "))
        };

        if !issues_only || has_issue {
            daily_rows.push(DailyDtrRow {
                date: date_str,
                employee_id: emp_id,
                employee_name: emp_name,
                am_in: slots.am_in,
                am_out: slots.am_out,
                pm_in: slots.pm_in,
                pm_out: slots.pm_out,
                ot_in: slots.ot_in,
                ot_out: slots.ot_out,
                total_hours: slots.total_hours,
                punch_count: day_punches.len(),
                status,
                has_issue,
            });
        }
    }

    DtrReport {
        filtered_punches,
        daily_rows,
        issues,
    }
}

fn fmt_time(p: &PunchRecord) -> String {
    p.timestamp.format("%H:%M:%S").to_string()
}

struct DailySlots {
    am_in: String,
    am_out: String,
    pm_in: String,
    pm_out: String,
    ot_in: String,
    ot_out: String,
    total_hours: String,
    has_missing_pair: bool,
}

fn assign_daily_slots(punches: &[&PunchRecord]) -> DailySlots {
    if punches.is_empty() {
        return DailySlots {
            am_in: String::new(),
            am_out: String::new(),
            pm_in: String::new(),
            pm_out: String::new(),
            ot_in: String::new(),
            ot_out: String::new(),
            total_hours: String::new(),
            has_missing_pair: false,
        };
    }

    let mut regular_punches: Vec<&PunchRecord> = Vec::new();
    let mut ot_punches: Vec<&PunchRecord> = Vec::new();
    for &p in punches {
        if p.punch_state == 4 || p.punch_state == 5 {
            ot_punches.push(p);
        } else {
            regular_punches.push(p);
        }
    }

    let noon = NaiveTime::from_hms_opt(12, 0, 0).expect("valid noon");
    let one_pm = NaiveTime::from_hms_opt(13, 0, 0).expect("valid 13:00");

    let mut am_in = String::new();
    let mut am_out = String::new();
    let mut pm_in = String::new();
    let mut pm_out = String::new();
    let mut ot_in = String::new();
    let mut ot_out = String::new();

    let mut reg_secs: i64 = 0;
    let mut reg_odd = false;
    let mut ot_secs: i64 = 0;
    let mut ot_odd = false;

    let rn = regular_punches.len();
    if rn % 2 == 1 {
        reg_odd = true;
        if rn >= 1 {
            am_in = fmt_time(regular_punches[0]);
        }
        if rn >= 2 {
            am_out = fmt_time(regular_punches[1]);
        }
        if rn >= 3 {
            pm_in = fmt_time(regular_punches[2]);
        }
        if rn >= 5 {
            pm_out = fmt_time(regular_punches[rn - 1]);
        }
    } else if rn == 2 {
        let first = regular_punches[0];
        let second = regular_punches[1];
        reg_secs = (second.timestamp - first.timestamp).num_seconds().max(0);
        if second.timestamp.time() < one_pm {
            am_in = fmt_time(first);
            am_out = fmt_time(second);
        } else if first.timestamp.time() >= noon {
            pm_in = fmt_time(first);
            pm_out = fmt_time(second);
        } else {
            am_in = fmt_time(first);
            pm_out = fmt_time(second);
        }
    } else if rn >= 4 {
        let am_span = (regular_punches[1].timestamp - regular_punches[0].timestamp)
            .num_seconds()
            .max(0);
        let pm_end = if rn == 4 { 3 } else if ot_punches.is_empty() { 3 } else { rn - 1 };
        let pm_span = (regular_punches[pm_end].timestamp - regular_punches[2].timestamp)
            .num_seconds()
            .max(0);
        reg_secs = am_span + pm_span;
        am_in = fmt_time(regular_punches[0]);
        am_out = fmt_time(regular_punches[1]);
        pm_in = fmt_time(regular_punches[2]);
        pm_out = fmt_time(regular_punches[pm_end]);

        if rn >= 6 && ot_punches.is_empty() {
            ot_in = fmt_time(regular_punches[4]);
            ot_out = fmt_time(regular_punches[rn - 1]);
            ot_secs = (regular_punches[rn - 1].timestamp - regular_punches[4].timestamp)
                .num_seconds()
                .max(0);
        }
    }

    if !ot_punches.is_empty() {
        let on = ot_punches.len();
        if on % 2 == 1 {
            ot_odd = true;
            ot_in = fmt_time(ot_punches[0]);
        } else {
            ot_in = fmt_time(ot_punches[0]);
            ot_out = fmt_time(ot_punches[on - 1]);
            ot_secs = (ot_punches[on - 1].timestamp - ot_punches[0].timestamp)
                .num_seconds()
                .max(0);
        }
    }

    let has_missing_pair = reg_odd || ot_odd;
    let total_hours = if has_missing_pair {
        String::new()
    } else {
        format!("{:.2}", (reg_secs + ot_secs) as f64 / 3600.0)
    };

    DailySlots {
        am_in,
        am_out,
        pm_in,
        pm_out,
        ot_in,
        ot_out,
        total_hours,
        has_missing_pair,
    }
}

/// Export daily DTR summary rows to CSV for HR / payroll review.
pub fn export_dtr_daily_csv(rows: &[DailyDtrRow], target: &Path) -> Result<usize, CoreError> {
    let mut writer = csv::Writer::from_path(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create DTR CSV '{}': {e}.",
            target.display()
        ))
    })?;

    writer
        .write_record([
            "date",
            "employee_id",
            "employee_name",
            "am_in",
            "am_out",
            "pm_in",
            "pm_out",
            "ot_in",
            "ot_out",
            "total_hours",
            "punch_count",
            "status",
        ])
        .map_err(|e| CoreError::Csv(format!("Failed writing DTR CSV header: {e}")))?;

    for row in rows {
        writer
            .write_record([
                row.date.as_str(),
                row.employee_id.as_str(),
                row.employee_name.as_str(),
                row.am_in.as_str(),
                row.am_out.as_str(),
                row.pm_in.as_str(),
                row.pm_out.as_str(),
                row.ot_in.as_str(),
                row.ot_out.as_str(),
                row.total_hours.as_str(),
                &row.punch_count.to_string(),
                row.status.as_str(),
            ])
            .map_err(|e| CoreError::Csv(format!("Failed writing DTR CSV row: {e}")))?;
    }

    writer
        .flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing DTR CSV: {e}")))?;
    Ok(rows.len())
}

/// Export raw individual punch events to CSV for audit trails.
pub fn export_dtr_raw_csv(punches: &[PunchRecord], target: &Path) -> Result<usize, CoreError> {
    let mut writer = csv::Writer::from_path(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create raw punches CSV '{}': {e}.",
            target.display()
        ))
    })?;

    writer
        .write_record([
            "date",
            "time",
            "employee_id",
            "employee_name",
            "punch_type",
            "verify_mode",
            "device_id",
            "work_code",
        ])
        .map_err(|e| CoreError::Csv(format!("Failed writing raw CSV header: {e}")))?;

    for p in punches {
        writer
            .write_record([
                &p.timestamp.format("%Y-%m-%d").to_string(),
                &p.timestamp.format("%H:%M:%S").to_string(),
                p.employee_id.as_str(),
                p.employee_name.as_str(),
                punch_state_label(p.punch_state),
                verify_mode_label(p.verify_mode),
                &p.device_id.to_string(),
                &p.work_code.to_string(),
            ])
            .map_err(|e| CoreError::Csv(format!("Failed writing raw CSV row: {e}")))?;
    }

    writer
        .flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing raw CSV: {e}")))?;
    Ok(punches.len())
}
