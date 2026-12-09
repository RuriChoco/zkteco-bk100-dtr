//! ZKTeco BK100 Pro USB attendance log (attlog.dat) parser, DTR checker, and CSV exporter.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use bk100_env::encoding::{decode_text_lossy, normalize_line_endings};
use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Weekday};

use crate::user_dat::UserRecord;
use crate::CoreError;

const RAPID_DUPLICATE_SECS: i64 = 120;

/// Configurable attendance and overtime classification flags for BK100 Pro logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DtrRules {
    /// Place 2-punch half-day logs into AM In/Out or PM In/Out based on punch timestamps.
    pub auto_half_day: bool,
    /// Route Saturday/Sunday regular-key scans into OT AM/PM automatically.
    pub weekend_as_ot: bool,
    /// Route 5th+ punches on even-punch workdays into OT AM/PM when OT keys were not pressed.
    pub auto_extra_punch_ot: bool,
}

impl Default for DtrRules {
    fn default() -> Self {
        Self {
            auto_half_day: true,
            weekend_as_ot: true,
            auto_extra_punch_ot: true,
        }
    }
}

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
    pub ot_am_in: String,
    pub ot_am_out: String,
    pub ot_pm_in: String,
    pub ot_pm_out: String,
    pub total_hours: String,
    pub punch_count: usize,
    pub status: String,
    pub has_issue: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DtrMonthOption {
    pub year: i32,
    pub month: u32,
    pub ym_key: String,
    pub label: String,
    pub clean_label: String,
    pub start_date: String,
    pub end_date: String,
    pub is_upcoming: bool,
}

#[derive(Debug, Clone)]
pub struct AttlogDataset {
    pub source_path: PathBuf,
    pub punches: Vec<PunchRecord>,
    pub parse_warnings: Vec<String>,
    pub min_date: Option<NaiveDate>,
    pub max_date: Option<NaiveDate>,
}

/// Full English month name for `month` (1..=12).
pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "",
    }
}

/// Number of calendar days in `(year, month)`, accounting for leap years.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_y, next_m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(next_y, next_m, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(31)
}

fn build_month_option(year: i32, month: u32, is_upcoming: bool) -> DtrMonthOption {
    let clean_label = format!("{} {year}", month_name(month));
    let label = if is_upcoming {
        format!("{clean_label} (No records yet)")
    } else {
        clean_label.clone()
    };
    let last_day = days_in_month(year, month);
    DtrMonthOption {
        year,
        month,
        ym_key: format!("{year}-{month:02}"),
        label,
        clean_label,
        start_date: format!("{year}-{month:02}-01"),
        end_date: format!("{year}-{month:02}-{last_day:02}"),
        is_upcoming,
    }
}

/// Build Month/Year filter options sorted newest-first, prefixed with the upcoming next month.
pub fn available_dtr_months(dataset: &AttlogDataset) -> Vec<DtrMonthOption> {
    let mut months: BTreeSet<(i32, u32)> = BTreeSet::new();
    for punch in &dataset.punches {
        let d = punch.timestamp.date();
        months.insert((d.year(), d.month()));
    }
    let Some(&(max_y, max_m)) = months.iter().next_back() else {
        return Vec::new();
    };
    let (next_y, next_m) = if max_m == 12 {
        (max_y + 1, 1)
    } else {
        (max_y, max_m + 1)
    };

    let mut out = Vec::with_capacity(months.len() + 1);
    out.push(build_month_option(next_y, next_m, true));
    for (year, month) in months.into_iter().rev() {
        out.push(build_month_option(year, month, false));
    }
    out
}

#[derive(Debug, Clone)]
pub struct DtrReport {
    pub filtered_punches: Vec<PunchRecord>,
    pub daily_rows: Vec<DailyDtrRow>,
    pub issues: Vec<DtrIssue>,
}

impl AttlogDataset {
    /// Re-resolve employee names from the current roster and optional full legal name overrides.
    pub fn rejoin_users_with_legal_names(
        &mut self,
        users: &[UserRecord],
        legal_names: &BTreeMap<String, String>,
    ) {
        let map = build_user_name_map(users, legal_names);
        for punch in &mut self.punches {
            let (name, unknown) = resolve_employee(&map, &punch.employee_id);
            punch.employee_name = name;
            punch.is_unknown_employee = unknown;
        }
    }

    /// Re-resolve employee names from the current roster after edits in the Employees tab.
    pub fn rejoin_users(&mut self, users: &[UserRecord]) {
        self.rejoin_users_with_legal_names(users, &BTreeMap::new());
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

fn build_user_name_map(
    users: &[UserRecord],
    legal_names: &BTreeMap<String, String>,
) -> HashMap<String, String> {
    users
        .iter()
        .map(|u| {
            let key = u.user_id.trim();
            let name = match legal_names.get(key).map(|s| s.trim()).filter(|s| !s.is_empty()) {
                Some(legal) => legal.to_string(),
                None if u.name.trim().is_empty() => "No name set".to_string(),
                None => u.name.clone(),
            };
            (key.to_string(), name)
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
    parse_attlog_file_with_legal_names(path, users, &BTreeMap::new())
}

/// Parse a ZKTeco attlog file with optional local Full Legal Name overrides for exports.
pub fn parse_attlog_file_with_legal_names(
    path: &Path,
    users: &[UserRecord],
    legal_names: &BTreeMap<String, String>,
) -> Result<AttlogDataset, CoreError> {
    let raw = fs::read(path).map_err(|e| {
        CoreError::Io(format!(
            "Could not read attendance file '{}': {e}.",
            path.display()
        ))
    })?;

    let (decoded, used_latin1) = decode_text_lossy(&raw);
    let normalized = normalize_line_endings(&decoded);
    let name_map = build_user_name_map(users, legal_names);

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

/// Filter punches, check DTR pairing and tap anomalies, and build daily summary rows using default rules.
pub fn analyze_dtr(
    dataset: &AttlogDataset,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    employee_query: &str,
    issues_only: bool,
) -> DtrReport {
    analyze_dtr_with_rules(
        dataset,
        from,
        to,
        employee_query,
        issues_only,
        DtrRules::default(),
    )
}

/// Filter punches, check DTR pairing and tap anomalies, and build daily summary rows with custom rules.
pub fn analyze_dtr_with_rules(
    dataset: &AttlogDataset,
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    employee_query: &str,
    issues_only: bool,
    rules: DtrRules,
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

        let slots = assign_daily_slots(date, &clean_punches, rules);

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
            slots.normal_status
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
                ot_am_in: slots.ot_am_in,
                ot_am_out: slots.ot_am_out,
                ot_pm_in: slots.ot_pm_in,
                ot_pm_out: slots.ot_pm_out,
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
    ot_am_in: String,
    ot_am_out: String,
    ot_pm_in: String,
    ot_pm_out: String,
    total_hours: String,
    has_missing_pair: bool,
    normal_status: String,
}

struct FourSlotPair {
    am_in: String,
    am_out: String,
    pm_in: String,
    pm_out: String,
    total_secs: i64,
    has_missing_pair: bool,
    half_day_tag: Option<&'static str>,
}

/// Pair chronological punches into AM In/Out and PM In/Out (shared by regular and OT punches).
fn pair_four_slots(punches: &[&PunchRecord], auto_half_day: bool) -> FourSlotPair {
    let mut am_in = String::new();
    let mut am_out = String::new();
    let mut pm_in = String::new();
    let mut pm_out = String::new();
    let mut total_secs: i64 = 0;
    let mut has_missing_pair = false;
    let mut half_day_tag = None;

    let noon = NaiveTime::from_hms_opt(12, 0, 0).expect("valid noon");
    let one_pm = NaiveTime::from_hms_opt(13, 0, 0).expect("valid 13:00");

    let n = punches.len();
    if n == 0 {
        return FourSlotPair {
            am_in,
            am_out,
            pm_in,
            pm_out,
            total_secs,
            has_missing_pair,
            half_day_tag,
        };
    }

    if n % 2 == 1 {
        has_missing_pair = true;
        if n == 1 {
            if auto_half_day && punches[0].timestamp.time() >= noon {
                pm_in = fmt_time(punches[0]);
            } else {
                am_in = fmt_time(punches[0]);
            }
        } else {
            am_in = fmt_time(punches[0]);
            am_out = fmt_time(punches[1]);
            if n >= 3 {
                pm_in = fmt_time(punches[2]);
            }
            if n >= 5 {
                pm_out = fmt_time(punches[n - 1]);
            }
        }
    } else if n == 2 {
        let first = punches[0];
        let second = punches[1];
        total_secs = (second.timestamp - first.timestamp).num_seconds().max(0);
        if auto_half_day && second.timestamp.time() < one_pm {
            am_in = fmt_time(first);
            am_out = fmt_time(second);
            half_day_tag = Some("AM");
        } else if auto_half_day && first.timestamp.time() >= noon {
            pm_in = fmt_time(first);
            pm_out = fmt_time(second);
            half_day_tag = Some("PM");
        } else {
            am_in = fmt_time(first);
            pm_out = fmt_time(second);
        }
    } else {
        // 4+ even punches: first two are AM In/Out, third and last are PM In/Out.
        let am_span = (punches[1].timestamp - punches[0].timestamp)
            .num_seconds()
            .max(0);
        let pm_span = (punches[n - 1].timestamp - punches[2].timestamp)
            .num_seconds()
            .max(0);
        total_secs = am_span + pm_span;
        am_in = fmt_time(punches[0]);
        am_out = fmt_time(punches[1]);
        pm_in = fmt_time(punches[2]);
        pm_out = fmt_time(punches[n - 1]);
    }

    FourSlotPair {
        am_in,
        am_out,
        pm_in,
        pm_out,
        total_secs,
        has_missing_pair,
        half_day_tag,
    }
}

fn assign_daily_slots(date: NaiveDate, punches: &[&PunchRecord], rules: DtrRules) -> DailySlots {
    if punches.is_empty() {
        return DailySlots {
            am_in: String::new(),
            am_out: String::new(),
            pm_in: String::new(),
            pm_out: String::new(),
            ot_am_in: String::new(),
            ot_am_out: String::new(),
            ot_pm_in: String::new(),
            ot_pm_out: String::new(),
            total_hours: String::new(),
            has_missing_pair: false,
            normal_status: "Complete".to_string(),
        };
    }

    let is_weekend = matches!(date.weekday(), Weekday::Sat | Weekday::Sun);
    let mut regular_punches: Vec<&PunchRecord> = Vec::new();
    let mut ot_punches: Vec<&PunchRecord> = Vec::new();
    for &p in punches {
        if p.punch_state == 4 || p.punch_state == 5 || (rules.weekend_as_ot && is_weekend) {
            ot_punches.push(p);
        } else {
            regular_punches.push(p);
        }
    }

    // When enabled, treat extra even punches beyond the 4 regular AM/PM slots as overtime.
    if rules.auto_extra_punch_ot
        && ot_punches.is_empty()
        && regular_punches.len() >= 6
        && regular_punches.len() % 2 == 0
    {
        ot_punches = regular_punches.split_off(4);
    }

    let reg = pair_four_slots(&regular_punches, rules.auto_half_day);
    let ot = pair_four_slots(&ot_punches, rules.auto_half_day);

    let has_missing_pair = reg.has_missing_pair || ot.has_missing_pair;
    let total_hours = if has_missing_pair {
        String::new()
    } else {
        format!("{:.2}", (reg.total_secs + ot.total_secs) as f64 / 3600.0)
    };

    let normal_status = if regular_punches.is_empty() && !ot_punches.is_empty() && is_weekend {
        match ot.half_day_tag {
            Some(tag) => format!("Weekend OT ({tag})"),
            None => "Weekend OT".to_string(),
        }
    } else if ot_punches.is_empty() {
        match reg.half_day_tag {
            Some(tag) => format!("Half-day ({tag})"),
            None => "Complete".to_string(),
        }
    } else {
        "Complete".to_string()
    };

    DailySlots {
        am_in: reg.am_in,
        am_out: reg.am_out,
        pm_in: reg.pm_in,
        pm_out: reg.pm_out,
        ot_am_in: ot.am_in,
        ot_am_out: ot.am_out,
        ot_pm_in: ot.pm_in,
        ot_pm_out: ot.pm_out,
        total_hours,
        has_missing_pair,
        normal_status,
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
            "ot_am_in",
            "ot_am_out",
            "ot_pm_in",
            "ot_pm_out",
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
                row.ot_am_in.as_str(),
                row.ot_am_out.as_str(),
                row.ot_pm_in.as_str(),
                row.ot_pm_out.as_str(),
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
