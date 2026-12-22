//! DPWH-compliant Daily Time Record (DTR) generator and embedded Base64 dtr.xls archive.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};

use crate::attlog::{days_in_month, month_name, DailyDtrRow};
use crate::dpwh_dtr_assets::{
    BAGONG_PILIPINAS_PNG_BASE64, BAGONG_PILIPINAS_PNG_LEN, DPWH_DTR_TEMPLATE_XLS_BASE64,
    DPWH_DTR_TEMPLATE_XLS_LEN, DPWH_SEAL_PNG_BASE64, DPWH_SEAL_PNG_LEN,
};
use crate::xlsx_io::{build_stored_zip, xml_escape};
use crate::CoreError;

const DPWH_CERTIFICATION_TEXT: &str =
    "          I certify on my honor that the above statement is correct and the above services were attached and applied to the public service at DPWH, 1st DEO, Pagadian City, Zamboanga del Sur, Philippines on";

/// Decode a standard RFC 4648 Base64 string (ignoring ASCII whitespace).
pub fn decode_base64(input: &str) -> Result<Vec<u8>, CoreError> {
    let mut out = Vec::with_capacity((input.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => {
                return Err(CoreError::BinaryFormat(format!(
                    "Invalid Base64 byte 0x{b:02X} in embedded DPWH template."
                )));
            }
        };
        buf = (buf << 6) | (val as u32);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }

    Ok(out)
}

/// Return the raw bytes of the embedded official DPWH dtr.xls template.
pub fn embedded_dtr_template_xls() -> Result<Vec<u8>, CoreError> {
    let bytes = decode_base64(DPWH_DTR_TEMPLATE_XLS_BASE64)?;
    if bytes.len() != DPWH_DTR_TEMPLATE_XLS_LEN {
        return Err(CoreError::BinaryFormat(format!(
            "Embedded dtr.xls decoded to {} bytes, expected {DPWH_DTR_TEMPLATE_XLS_LEN}.",
            bytes.len()
        )));
    }
    Ok(bytes)
}

/// Return the raw PNG bytes of the official DPWH circular seal extracted from dtr.xls.
pub fn embedded_dpwh_seal_png() -> Result<Vec<u8>, CoreError> {
    let bytes = decode_base64(DPWH_SEAL_PNG_BASE64)?;
    if bytes.len() != DPWH_SEAL_PNG_LEN {
        return Err(CoreError::BinaryFormat(format!(
            "Embedded DPWH seal PNG decoded to {} bytes, expected {DPWH_SEAL_PNG_LEN}.",
            bytes.len()
        )));
    }
    Ok(bytes)
}

/// Return the raw PNG bytes of the embedded Bagong Pilipinas logo.
pub fn embedded_bagong_pilipinas_png() -> Result<Vec<u8>, CoreError> {
    let bytes = decode_base64(BAGONG_PILIPINAS_PNG_BASE64)?;
    if bytes.len() != BAGONG_PILIPINAS_PNG_LEN {
        return Err(CoreError::BinaryFormat(format!(
            "Embedded Bagong Pilipinas PNG decoded to {} bytes, expected {BAGONG_PILIPINAS_PNG_LEN}.",
            bytes.len()
        )));
    }
    Ok(bytes)
}

/// Save a copy of the original embedded DPWH blank dtr.xls template to disk.
pub fn export_dpwh_template_xls(target: &Path) -> Result<usize, CoreError> {
    let bytes = embedded_dtr_template_xls()?;
    let mut file = File::create(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create DPWH template file '{}': {e}.",
            target.display()
        ))
    })?;
    file.write_all(&bytes).map_err(|e| {
        CoreError::Io(format!(
            "Failed writing DPWH template file '{}': {e}.",
            target.display()
        ))
    })?;
    file.flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing DPWH template file: {e}")))?;
    Ok(bytes.len())
}

/// Summary of a bulk per-employee folder export of DPWH DTR workbooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DpwhBulkExportReport {
    pub file_count: usize,
    pub employee_count: usize,
    pub month_count: usize,
    pub files: Vec<PathBuf>,
}

fn sanitize_filename_segment(raw: &str, fallback: &str) -> String {
    let mapped: String = raw
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => ' ',
            c if c.is_control() => ' ',
            _ => c,
        })
        .collect();
    let collapsed = mapped.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_matches(|c: char| c == ' ' || c == '.');
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Format an individual DPWH DTR filename as `<id>-<name>-<YYYY-MM>-DPWH-DTR.xlsx`.
pub fn format_dpwh_dtr_filename(emp_id: &str, emp_name: &str, year: i32, month: u32) -> String {
    let clean_id = sanitize_filename_segment(emp_id, "0");
    let raw_name = emp_name.trim();
    let clean_name = if raw_name.is_empty()
        || raw_name == "No name set"
        || raw_name == "Unknown employee"
    {
        "Unknown".to_string()
    } else {
        sanitize_filename_segment(raw_name, "Unknown")
    };
    format!("{clean_id}-{clean_name}-{year}-{month:02}-DPWH-DTR.xlsx")
}

fn natural_id_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    match (a.trim().parse::<u64>(), b.trim().parse::<u64>()) {
        (Ok(na), Ok(nb)) => na.cmp(&nb).then_with(|| a.cmp(b)),
        _ => a.cmp(b),
    }
}

fn group_dpwh_rows<'a>(
    rows: &'a [DailyDtrRow],
) -> Result<BTreeMap<(i32, u32, String), Vec<&'a DailyDtrRow>>, CoreError> {
    if rows.is_empty() {
        return Err(CoreError::Validation(
            "No schedule rows available to generate DPWH DTR files.".to_string(),
        ));
    }

    let mut groups: BTreeMap<(i32, u32, String), Vec<&DailyDtrRow>> = BTreeMap::new();
    for row in rows {
        let Ok(date) = NaiveDate::parse_from_str(&row.date, "%Y-%m-%d") else {
            continue;
        };
        groups
            .entry((date.year(), date.month(), row.employee_id.clone()))
            .or_default()
            .push(row);
    }

    if groups.is_empty() {
        return Err(CoreError::Validation(
            "No valid dated attendance records found for DPWH DTR export.".to_string(),
        ));
    }

    Ok(groups)
}

fn build_dpwh_workbook_bytes(
    groups: Vec<((i32, u32, String), Vec<&DailyDtrRow>)>,
    seal_png: &[u8],
    bagong_pilipinas_png: &[u8],
) -> Vec<u8> {
    let mut unique_months = BTreeSet::new();
    for &((y, m, _), _) in &groups {
        unique_months.insert((y, m));
    }
    let multi_month = unique_months.len() > 1;

    let mut used_sheet_names = BTreeSet::new();
    let mut sheet_meta: Vec<(String, String)> = Vec::with_capacity(groups.len());
    let mut zip_entries: Vec<(String, Vec<u8>)> = Vec::new();

    for (idx, ((year, month, emp_id), emp_rows)) in groups.into_iter().enumerate() {
        let sheet_num = idx + 1;
        let emp_name = emp_rows
            .first()
            .map(|r| r.employee_name.as_str())
            .unwrap_or("Unknown");
        let sheet_name = make_unique_sheet_name(
            emp_id.as_str(),
            emp_name,
            year,
            month,
            multi_month,
            &mut used_sheet_names,
        );
        let sheet_xml = build_dpwh_sheet_xml(year, month, &emp_id, emp_name, &emp_rows);
        sheet_meta.push((sheet_name, format!("worksheets/sheet{sheet_num}.xml")));

        zip_entries.push((
            format!("xl/worksheets/sheet{sheet_num}.xml"),
            sheet_xml.into_bytes(),
        ));
        zip_entries.push((
            format!("xl/worksheets/_rels/sheet{sheet_num}.xml.rels"),
            SHEET_RELS_XML.as_bytes().to_vec(),
        ));
    }

    let sheet_count = sheet_meta.len();
    let content_types = build_content_types_xml(sheet_count);
    let workbook_xml = build_workbook_xml(&sheet_meta);
    let workbook_rels = build_workbook_rels_xml(sheet_count);

    let mut final_entries: Vec<(&str, Vec<u8>)> = Vec::new();
    let owned_entries: Vec<(String, Vec<u8>)> = {
        let mut v = vec![
            ("[Content_Types].xml".to_string(), content_types.into_bytes()),
            ("_rels/.rels".to_string(), ROOT_RELS_XML.as_bytes().to_vec()),
            ("xl/workbook.xml".to_string(), workbook_xml.into_bytes()),
            (
                "xl/_rels/workbook.xml.rels".to_string(),
                workbook_rels.into_bytes(),
            ),
            ("xl/styles.xml".to_string(), DPWH_STYLES_XML.as_bytes().to_vec()),
            (
                "xl/drawings/drawing1.xml".to_string(),
                DPWH_DRAWING_XML.as_bytes().to_vec(),
            ),
            (
                "xl/drawings/_rels/drawing1.xml.rels".to_string(),
                DPWH_DRAWING_RELS_XML.as_bytes().to_vec(),
            ),
            ("xl/media/image1.png".to_string(), seal_png.to_vec()),
            ("xl/media/image2.png".to_string(), bagong_pilipinas_png.to_vec()),
        ];
        v.extend(zip_entries);
        v
    };

    for (name, bytes) in &owned_entries {
        final_entries.push((name.as_str(), bytes.clone()));
    }

    build_stored_zip(&final_entries)
}

/// Export DPWH-compliant monthly Daily Time Record (.xlsx) with one sheet per employee per month.
pub fn export_dpwh_dtr_xlsx(rows: &[DailyDtrRow], target: &Path) -> Result<usize, CoreError> {
    let groups = group_dpwh_rows(rows)?;
    let seal_png = embedded_dpwh_seal_png()?;
    let bagong_pilipinas_png = embedded_bagong_pilipinas_png()?;
    let ordered: Vec<_> = groups.into_iter().collect();
    let sheet_count = ordered.len();
    let zip_bytes = build_dpwh_workbook_bytes(ordered, &seal_png, &bagong_pilipinas_png);

    let mut file = File::create(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create DPWH DTR file '{}': {e}.",
            target.display()
        ))
    })?;
    file.write_all(&zip_bytes).map_err(|e| {
        CoreError::Io(format!(
            "Failed writing DPWH DTR file '{}': {e}.",
            target.display()
        ))
    })?;
    file.flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing DPWH DTR file: {e}")))?;

    Ok(sheet_count)
}

/// Export one DPWH DTR `.xlsx` file per employee per month into `target_dir`.
pub fn export_dpwh_dtr_folder(
    rows: &[DailyDtrRow],
    target_dir: &Path,
) -> Result<DpwhBulkExportReport, CoreError> {
    let groups = group_dpwh_rows(rows)?;
    fs::create_dir_all(target_dir).map_err(|e| {
        CoreError::Io(format!(
            "Could not create export folder '{}': {e}.",
            target_dir.display()
        ))
    })?;

    let seal_png = embedded_dpwh_seal_png()?;
    let bagong_pilipinas_png = embedded_bagong_pilipinas_png()?;

    let mut ordered: Vec<_> = groups.into_iter().collect();
    ordered.sort_by(|((y1, m1, id1), _), ((y2, m2, id2), _)| {
        (*y2, *m2)
            .cmp(&(*y1, *m1))
            .then_with(|| natural_id_cmp(id1, id2))
    });

    let mut unique_employees = BTreeSet::new();
    let mut unique_months = BTreeSet::new();
    let mut used_names_lower = BTreeSet::new();
    let mut files = Vec::with_capacity(ordered.len());

    for ((year, month, emp_id), emp_rows) in ordered {
        unique_employees.insert(emp_id.clone());
        unique_months.insert((year, month));

        let emp_name = emp_rows
            .first()
            .map(|r| r.employee_name.as_str())
            .unwrap_or("Unknown");
        let base_name = format_dpwh_dtr_filename(&emp_id, emp_name, year, month);
        let stem = base_name.strip_suffix(".xlsx").unwrap_or(&base_name);

        let mut candidate = base_name.clone();
        let mut seq = 2usize;
        while used_names_lower.contains(&candidate.to_ascii_lowercase()) {
            candidate = format!("{stem} ({seq}).xlsx");
            seq += 1;
        }
        used_names_lower.insert(candidate.to_ascii_lowercase());

        let zip_bytes = build_dpwh_workbook_bytes(
            vec![((year, month, emp_id), emp_rows)],
            &seal_png,
            &bagong_pilipinas_png,
        );
        let out_path = target_dir.join(&candidate);
        let mut file = File::create(&out_path).map_err(|e| {
            CoreError::Io(format!(
                "Could not create DPWH DTR file '{}': {e}.",
                out_path.display()
            ))
        })?;
        file.write_all(&zip_bytes).map_err(|e| {
            CoreError::Io(format!(
                "Failed writing DPWH DTR file '{}': {e}.",
                out_path.display()
            ))
        })?;
        file.flush()
            .map_err(|e| CoreError::Io(format!("Failed flushing DPWH DTR file: {e}")))?;
        files.push(out_path);
    }

    Ok(DpwhBulkExportReport {
        file_count: files.len(),
        employee_count: unique_employees.len(),
        month_count: unique_months.len(),
        files,
    })
}

fn parse_hms(raw: &str) -> Option<NaiveTime> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    NaiveTime::parse_from_str(trimmed, "%H:%M:%S")
        .or_else(|_| NaiveTime::parse_from_str(trimmed, "%H:%M"))
        .ok()
}

/// Format an AM time for the DPWH DTR grid (08:00-12:00).
fn fmt_am_cell(raw: &str) -> String {
    let Some(t) = parse_hms(raw) else {
        return String::new();
    };
    t.format("%H:%M").to_string()
}

/// Format a PM time in 12-hour HH:MM matching DPWH Row 9 ("P.M. 01:00-05:00").
fn fmt_pm_cell(raw: &str) -> String {
    let Some(t) = parse_hms(raw) else {
        return String::new();
    };
    t.format("%I:%M").to_string()
}

/// Compute weekday undertime in minutes against DPWH office hours (08:00-12:00 AM, 13:00-17:00 PM).
pub fn compute_dpwh_undertime_minutes(date: NaiveDate, row: &DailyDtrRow) -> u32 {
    if matches!(date.weekday(), Weekday::Sat | Weekday::Sun) {
        return 0;
    }
    let am_start = NaiveTime::from_hms_opt(8, 0, 0).expect("valid time");
    let am_end = NaiveTime::from_hms_opt(12, 0, 0).expect("valid time");
    let pm_start = NaiveTime::from_hms_opt(13, 0, 0).expect("valid time");
    let pm_end = NaiveTime::from_hms_opt(17, 0, 0).expect("valid time");

    let mut total_mins: i64 = 0;
    if let Some(am_in) = parse_hms(&row.am_in) {
        if am_in > am_start {
            total_mins += (am_in - am_start).num_minutes();
        }
    }
    if let Some(am_out) = parse_hms(&row.am_out) {
        if am_out < am_end {
            total_mins += (am_end - am_out).num_minutes();
        }
    }
    if let Some(pm_in) = parse_hms(&row.pm_in) {
        if pm_in > pm_start {
            total_mins += (pm_in - pm_start).num_minutes();
        }
    }
    if let Some(pm_out) = parse_hms(&row.pm_out) {
        if pm_out < pm_end {
            total_mins += (pm_end - pm_out).num_minutes();
        }
    }

    total_mins.max(0) as u32
}

fn fmt_undertime(mins: u32) -> String {
    if mins == 0 {
        return String::new();
    }
    format!("{}:{:02}", mins / 60, mins % 60)
}

fn make_unique_sheet_name(
    emp_id: &str,
    emp_name: &str,
    year: i32,
    month: u32,
    include_ym: bool,
    used: &mut BTreeSet<String>,
) -> String {
    let clean = |s: &str| -> String {
        s.chars()
            .map(|c| match c {
                ':' | '\\' | '/' | '?' | '*' | '[' | ']' => ' ',
                _ => c,
            })
            .collect::<String>()
            .trim()
            .to_string()
    };

    let base_label = if emp_name.is_empty() || emp_name == "No name set" || emp_name == "Unknown employee" {
        format!("ID {}", clean(emp_id))
    } else {
        format!("{} {}", clean(emp_id), clean(emp_name))
    };

    let raw = if include_ym {
        format!("{base_label} {year}-{month:02}")
    } else {
        base_label
    };

    let truncate_31 = |s: &str| -> String {
        let mut out: String = s.chars().take(31).collect();
        while out.ends_with('\'') || out.ends_with(' ') {
            out.pop();
        }
        if out.is_empty() {
            "DTR".to_string()
        } else {
            out
        }
    };

    let mut candidate = truncate_31(&raw);
    let mut seq = 2usize;
    while used.contains(&candidate) {
        let suffix = format!(" ({seq})");
        let head: String = raw.chars().take(31 - suffix.len()).collect();
        candidate = format!("{}{suffix}", head.trim_end());
        seq += 1;
    }
    used.insert(candidate.clone());
    candidate
}

fn cell_str(cell_ref: &str, style: usize, text: &str) -> String {
    format!(
        "<c r=\"{cell_ref}\" t=\"inlineStr\" s=\"{style}\"><is><t xml:space=\"preserve\">{}</t></is></c>",
        xml_escape(text)
    )
}

fn cell_blank(cell_ref: &str, style: usize) -> String {
    format!("<c r=\"{cell_ref}\" s=\"{style}\"/>")
}

fn cell_num(cell_ref: &str, style: usize, val: u32) -> String {
    format!("<c r=\"{cell_ref}\" s=\"{style}\"><v>{val}</v></c>")
}

fn build_dpwh_sheet_xml(
    year: i32,
    month: u32,
    emp_id: &str,
    emp_name: &str,
    emp_rows: &[&DailyDtrRow],
) -> String {
    let mut by_day: BTreeMap<u32, &DailyDtrRow> = BTreeMap::new();
    for &r in emp_rows {
        if let Ok(d) = NaiveDate::parse_from_str(&r.date, "%Y-%m-%d") {
            by_day.insert(d.day(), r);
        }
    }

    let max_day = days_in_month(year, month);
    let m = month_name(month);
    let period_label = format!("{m} 01, {year} - {m} {max_day:02}, {year}");
    let sig_name = if emp_name.trim().is_empty() || emp_name == "No name set" {
        format!("EMPLOYEE ID {emp_id}")
    } else {
        emp_name.to_uppercase()
    };

    let mut out = String::with_capacity(24_576);
    out.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<sheetPr><pageSetUpPr fitToPage=\"1\"/></sheetPr>\
<sheetViews><sheetView showGridLines=\"1\" workbookViewId=\"0\"/></sheetViews>\
<cols>\
<col min=\"1\" max=\"1\" width=\"6.7\" customWidth=\"1\"/>\
<col min=\"2\" max=\"5\" width=\"9.2\" customWidth=\"1\"/>\
<col min=\"6\" max=\"6\" width=\"13.8\" customWidth=\"1\"/>\
<col min=\"7\" max=\"7\" width=\"11.0\" customWidth=\"1\"/>\
<col min=\"8\" max=\"8\" width=\"8.0\" customWidth=\"1\"/>\
<col min=\"9\" max=\"9\" width=\"19.0\" customWidth=\"1\"/>\
</cols><sheetData>",
    );

    // Rows 1-5: Official DPWH header block matching assets/xlsx/dtr.xls
    out.push_str(&format!(
        "<row r=\"1\" ht=\"13\" customHeight=\"1\">{}</row>",
        cell_str("A1", 1, "Republic of the Philippines")
    ));
    out.push_str(&format!(
        "<row r=\"2\" ht=\"13\" customHeight=\"1\">{}</row>",
        cell_str("A2", 2, "DEPARTMENT OF PUBLIC WORKS AND HIGHWAYS")
    ));
    out.push_str(&format!(
        "<row r=\"3\" ht=\"14\" customHeight=\"1\">{}</row>",
        cell_str("A3", 3, "OFFICE OF THE DISTRICT ENGINEER")
    ));
    out.push_str(&format!(
        "<row r=\"4\" ht=\"13\" customHeight=\"1\">{}</row>",
        cell_str("A4", 1, "Zamboanga del Sur Engineering District")
    ));
    out.push_str(&format!(
        "<row r=\"5\" ht=\"13\" customHeight=\"1\">{}</row>",
        cell_str("A5", 1, "Pagadian City")
    ));
    out.push_str("<row r=\"6\" ht=\"8\" customHeight=\"1\"/>");
    out.push_str(&format!(
        "<row r=\"7\" ht=\"20\" customHeight=\"1\">{}</row>",
        cell_str("A7", 4, "DAILY TIME RECORD")
    ));
    out.push_str(&format!(
        "<row r=\"8\" ht=\"18\" customHeight=\"1\">{}</row>",
        cell_str("A8", 5, "OFFICE HOURS")
    ));

    // Row 9: Regular Days + Period of
    out.push_str(&format!(
        "<row r=\"9\" ht=\"14\" customHeight=\"1\">{}{}{}{}{}</row>",
        cell_str("A9", 6, "Regular Days"),
        cell_str("C9", 6, "A.M. 08:00-12:00    P.M. 01:00-05:00"),
        cell_str("G9", 7, "Period of "),
        cell_str("H9", 8, &period_label),
        cell_blank("I9", 8),
    ));

    // Row 10: Saturday/Sunday hours (employee identity belongs only on the signature line below)
    out.push_str(&format!(
        "<row r=\"10\" ht=\"14\" customHeight=\"1\">{}{}</row>",
        cell_str("A10", 6, "Saturday/Sunday"),
        cell_str("C10", 6, "A.M. 08:00-12:00    P.M. 01:00-05:00"),
    ));

    out.push_str("<row r=\"11\" ht=\"8\" customHeight=\"1\"/>");

    // Rows 12-13: Grid header
    out.push_str(&format!(
        "<row r=\"12\" ht=\"17\" customHeight=\"1\">{}{}{}{}{}{}{}{}{}</row>",
        cell_str("A12", 9, "Day"),
        cell_str("B12", 9, "A. M."),
        cell_blank("C12", 9),
        cell_str("D12", 9, "P. M."),
        cell_blank("E12", 9),
        cell_str("F12", 9, "UNDERTIME"),
        cell_str("G12", 9, "REMARKS"),
        cell_blank("H12", 9),
        cell_blank("I12", 9),
    ));
    out.push_str(&format!(
        "<row r=\"13\" ht=\"17\" customHeight=\"1\">{}{}{}{}{}{}{}{}{}</row>",
        cell_blank("A13", 9),
        cell_str("B13", 10, "IN"),
        cell_str("C13", 10, "OUT"),
        cell_str("D13", 10, "IN"),
        cell_str("E13", 10, "OUT"),
        cell_str("F13", 10, "Hours:Minutes"),
        cell_blank("G13", 9),
        cell_blank("H13", 9),
        cell_blank("I13", 9),
    ));

    // Rows 14-44: Days 1 through 31
    let mut total_undertime_mins: u32 = 0;
    let mut weekend_merges: Vec<String> = Vec::new();
    let cell_text_or_blank = |cell_ref: &str, style: usize, text: &str| -> String {
        if text.is_empty() {
            cell_blank(cell_ref, style)
        } else {
            cell_str(cell_ref, style, text)
        }
    };

    for day in 1..=31u32 {
        let r = 13 + day;
        let date_opt = if day <= max_day {
            NaiveDate::from_ymd_opt(year, month, day)
        } else {
            None
        };

        // Official DPWH DTR sheet rules:
        // - Remarks (G14:I44) stay blank on every row; staff write remarks manually by hand.
        // - Holidays stay as 4 unmerged blank time boxes (B..E) with Remarks blank
        //   (kept here so any future holiday handling preserves blank time cells).
        // - Unworked Saturday/Sunday rows merge B{r}:E{r} with centered red SATURDAY/SUNDAY.
        // - Worked overtime (including Saturday/Sunday OT) uses plain black time cells in B..E
        //   just like a normal working day, with no red highlight and no B:E merge.
        let times_opt = date_opt.and_then(|date| {
            by_day.get(&day).and_then(|rec| {
                let am_in_raw = if !rec.am_in.is_empty() {
                    &rec.am_in
                } else {
                    &rec.ot_am_in
                };
                let am_out_raw = if !rec.am_out.is_empty() {
                    &rec.am_out
                } else {
                    &rec.ot_am_out
                };
                let pm_in_raw = if !rec.pm_in.is_empty() {
                    &rec.pm_in
                } else {
                    &rec.ot_pm_in
                };
                let pm_out_raw = if !rec.pm_out.is_empty() {
                    &rec.pm_out
                } else {
                    &rec.ot_pm_out
                };
                let has_any_time = !am_in_raw.is_empty()
                    || !am_out_raw.is_empty()
                    || !pm_in_raw.is_empty()
                    || !pm_out_raw.is_empty();
                has_any_time.then(|| {
                    (
                        date,
                        *rec,
                        fmt_am_cell(am_in_raw),
                        fmt_am_cell(am_out_raw),
                        fmt_pm_cell(pm_in_raw),
                        fmt_pm_cell(pm_out_raw),
                    )
                })
            })
        });

        let (b_cell, c_cell, d_cell, e_cell, f_cell) =
            if let Some((date, rec, am_in, am_out, pm_in, pm_out)) = times_opt {
                let ut_mins = compute_dpwh_undertime_minutes(date, rec);
                total_undertime_mins += ut_mins;
                let ut_str = fmt_undertime(ut_mins);
                (
                    cell_text_or_blank(&format!("B{r}"), 10, &am_in),
                    cell_text_or_blank(&format!("C{r}"), 10, &am_out),
                    cell_text_or_blank(&format!("D{r}"), 10, &pm_in),
                    cell_text_or_blank(&format!("E{r}"), 10, &pm_out),
                    cell_text_or_blank(&format!("F{r}"), 10, &ut_str),
                )
            } else if let Some(label) = date_opt.and_then(|date| match date.weekday() {
                Weekday::Sat => Some("SATURDAY"),
                Weekday::Sun => Some("SUNDAY"),
                _ => None,
            }) {
                weekend_merges.push(format!("B{r}:E{r}"));
                (
                    cell_str(&format!("B{r}"), 18, label),
                    cell_blank(&format!("C{r}"), 18),
                    cell_blank(&format!("D{r}"), 18),
                    cell_blank(&format!("E{r}"), 18),
                    cell_blank(&format!("F{r}"), 10),
                )
            } else {
                // Unworked weekday, holiday, or overflow day (> max_day): 4 blank time boxes.
                (
                    cell_blank(&format!("B{r}"), 10),
                    cell_blank(&format!("C{r}"), 10),
                    cell_blank(&format!("D{r}"), 10),
                    cell_blank(&format!("E{r}"), 10),
                    cell_blank(&format!("F{r}"), 10),
                )
            };

        out.push_str(&format!(
            "<row r=\"{r}\" ht=\"15.5\" customHeight=\"1\">{}{}{}{}{}{}{}{}{}</row>",
            cell_num(&format!("A{r}"), 10, day),
            b_cell,
            c_cell,
            d_cell,
            e_cell,
            f_cell,
            cell_blank(&format!("G{r}"), 11),
            cell_blank(&format!("H{r}"), 11),
            cell_blank(&format!("I{r}"), 11),
        ));
    }

    // Row 45: TOTAL UNDERTIME
    let total_ut_text = if total_undertime_mins > 0 {
        fmt_undertime(total_undertime_mins)
    } else {
        "0:00".to_string()
    };
    out.push_str(&format!(
        "<row r=\"45\" ht=\"17\" customHeight=\"1\">{}{}</row>",
        cell_str("C45", 12, "TOTAL UNDERTIME "),
        cell_str("F45", 13, &total_ut_text),
    ));

    out.push_str("<row r=\"46\" ht=\"8\" customHeight=\"1\"/>");

    // Rows 47-49: Official DPWH certification paragraph
    out.push_str(&format!(
        "<row r=\"47\" ht=\"15\" customHeight=\"1\">{}</row>",
        cell_str("A47", 14, DPWH_CERTIFICATION_TEXT)
    ));
    out.push_str("<row r=\"48\" ht=\"14\" customHeight=\"1\"/>");
    out.push_str("<row r=\"49\" ht=\"12\" customHeight=\"1\"/>");
    out.push_str("<row r=\"50\" ht=\"10\" customHeight=\"1\"/>");

    // Row 51-52: Employee signature over printed name
    out.push_str(&format!(
        "<row r=\"51\" ht=\"15\" customHeight=\"1\">{}{}</row>",
        cell_str("H51", 15, &sig_name),
        cell_blank("I51", 15),
    ));
    out.push_str(&format!(
        "<row r=\"52\" ht=\"13\" customHeight=\"1\">{}</row>",
        cell_str("H52", 16, "Signature Over Printed Name")
    ));

    // Rows 53-56: Recommending for Approval, Approved by, and Timekeeper stamp line
    out.push_str(&format!(
        "<row r=\"53\" ht=\"14\" customHeight=\"1\">{}{}</row>",
        cell_str("A53", 17, "Recommending for Approval:"),
        cell_str("E53", 17, "Approved by:"),
    ));
    out.push_str("<row r=\"54\" ht=\"14\" customHeight=\"1\"/>");
    out.push_str("<row r=\"55\" ht=\"12\" customHeight=\"1\"/>");
    out.push_str(&format!(
        "<row r=\"56\" ht=\"14\" customHeight=\"1\">{}{}{}{}{}{}{}</row>",
        cell_blank("A56", 8),
        cell_blank("B56", 8),
        cell_blank("C56", 8),
        cell_blank("E56", 8),
        cell_blank("F56", 8),
        cell_blank("H56", 8),
        cell_blank("I56", 8),
    ));

    out.push_str("</sheetData>");

    // Merged cell ranges matching assets/xlsx/dtr.xls
    let mut merges: Vec<String> = vec![
        "A1:I1".to_string(),
        "A2:I2".to_string(),
        "A3:I3".to_string(),
        "A4:I4".to_string(),
        "A5:I5".to_string(),
        "A7:I7".to_string(),
        "A8:I8".to_string(),
        "A9:B9".to_string(),
        "C9:F9".to_string(),
        "H9:I9".to_string(),
        "A10:B10".to_string(),
        "C10:F10".to_string(),
        "A12:A13".to_string(),
        "B12:C12".to_string(),
        "D12:E12".to_string(),
        "G12:I13".to_string(),
    ];
    for r in 14..=44 {
        merges.push(format!("G{r}:I{r}"));
    }
    merges.extend(weekend_merges);
    merges.extend([
        "C45:E45".to_string(),
        "A47:I49".to_string(),
        "H51:I51".to_string(),
        "H52:I52".to_string(),
        "A53:C53".to_string(),
        "E53:F53".to_string(),
        "A56:C56".to_string(),
        "E56:F56".to_string(),
        "H56:I56".to_string(),
    ]);

    out.push_str(&format!("<mergeCells count=\"{}\">", merges.len()));
    for m in &merges {
        out.push_str(&format!("<mergeCell ref=\"{m}\"/>"));
    }
    out.push_str("</mergeCells>");

    // Clean single-page A4 Portrait print setup + DPWH seal drawing link
    out.push_str(
        "<pageMargins left=\"0.35\" right=\"0.35\" top=\"0.35\" bottom=\"0.35\" header=\"0.2\" footer=\"0.2\"/>\
<pageSetup paperSize=\"9\" orientation=\"portrait\" fitToWidth=\"1\" fitToHeight=\"1\"/>\
<drawing r:id=\"rId1\"/>\
</worksheet>",
    );

    out
}

fn build_content_types_xml(sheet_count: usize) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Default Extension=\"png\" ContentType=\"image/png\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
<Override PartName=\"/xl/drawings/drawing1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawing+xml\"/>",
    );
    for idx in 1..=sheet_count {
        out.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{idx}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"
        ));
    }
    out.push_str("</Types>");
    out
}

fn build_workbook_xml(sheets: &[(String, String)]) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>",
    );
    for (idx, (name, _)) in sheets.iter().enumerate() {
        let id = idx + 1;
        out.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{id}\" r:id=\"rId{id}\"/>",
            xml_escape(name)
        ));
    }
    out.push_str("</sheets></workbook>");
    out
}

fn build_workbook_rels_xml(sheet_count: usize) -> String {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">",
    );
    for idx in 1..=sheet_count {
        out.push_str(&format!(
            "<Relationship Id=\"rId{idx}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{idx}.xml\"/>"
        ));
    }
    let style_rid = sheet_count + 1;
    out.push_str(&format!(
        "<Relationship Id=\"rId{style_rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>"
    ));
    out.push_str("</Relationships>");
    out
}

const ROOT_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";

const SHEET_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing\" Target=\"../drawings/drawing1.xml\"/>\
</Relationships>";

const DPWH_DRAWING_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/image1.png\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/image2.png\"/>\
</Relationships>";

// Anchors the DPWH circular seal on the left (B1..C5) and Bagong Pilipinas logo on the right (I1..I5).
const DPWH_DRAWING_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<xdr:wsDr xmlns:xdr=\"http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing\" \
xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<xdr:twoCellAnchor editAs=\"oneCell\">\
<xdr:from><xdr:col>1</xdr:col><xdr:colOff>120000</xdr:colOff><xdr:row>0</xdr:row><xdr:rowOff>15000</xdr:rowOff></xdr:from>\
<xdr:to><xdr:col>2</xdr:col><xdr:colOff>380000</xdr:colOff><xdr:row>5</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>\
<xdr:pic>\
<xdr:nvPicPr><xdr:cNvPr id=\"1\" name=\"DPWH Seal\" descr=\"DPWH.png\"/><xdr:cNvPicPr/></xdr:nvPicPr>\
<xdr:blipFill><a:blip r:embed=\"rId1\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill>\
<xdr:spPr><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></xdr:spPr>\
</xdr:pic><xdr:clientData/>\
</xdr:twoCellAnchor>\
<xdr:twoCellAnchor editAs=\"oneCell\">\
<xdr:from><xdr:col>8</xdr:col><xdr:colOff>190000</xdr:colOff><xdr:row>0</xdr:row><xdr:rowOff>15000</xdr:rowOff></xdr:from>\
<xdr:to><xdr:col>8</xdr:col><xdr:colOff>1075000</xdr:colOff><xdr:row>5</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>\
<xdr:pic>\
<xdr:nvPicPr><xdr:cNvPr id=\"2\" name=\"Bagong Pilipinas\" descr=\"BAGONG-PILIPINAS-LOGO-1-1.png\"/><xdr:cNvPicPr/></xdr:nvPicPr>\
<xdr:blipFill><a:blip r:embed=\"rId2\"/><a:srcRect l=\"9767\" t=\"12500\" r=\"8372\" b=\"14286\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill>\
<xdr:spPr><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></xdr:spPr>\
</xdr:pic><xdr:clientData/>\
</xdr:twoCellAnchor></xdr:wsDr>";

// Style indices used by build_dpwh_sheet_xml:
// 0: default | 1: Arial 9 center | 2: Arial 9 bold center | 3: Arial 10 bold center
// 4: Arial 14 bold center | 5: Arial 9 bold underline left | 6: Arial 9 left
// 7: Arial 9 right | 8: Arial 9 center + bottom border | 9: Arial 9 bold center + box border
// 10: Arial 9 center + box border | 11: Arial 9 left + box border | 12: Arial 9 bold right
// 13: Arial 9 bold center + top/bottom border | 14: Arial 9 wrap left | 15: Arial 9 bold center + bottom border
// 16: Arial 8 italic center | 17: Arial 8 italic left | 18: Arial 9 red center + box border
const DPWH_STYLES_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
<fonts count=\"7\">\
<font><sz val=\"9\"/><name val=\"Arial\"/></font>\
<font><b/><sz val=\"9\"/><name val=\"Arial\"/></font>\
<font><b/><sz val=\"10\"/><name val=\"Arial\"/></font>\
<font><b/><sz val=\"14\"/><name val=\"Arial\"/></font>\
<font><b/><u/><sz val=\"9\"/><name val=\"Arial\"/></font>\
<font><i/><sz val=\"8\"/><name val=\"Arial\"/></font>\
<font><sz val=\"9\"/><color rgb=\"FFC00000\"/><name val=\"Arial\"/></font>\
</fonts>\
<fills count=\"2\">\
<fill><patternFill patternType=\"none\"/></fill>\
<fill><patternFill patternType=\"gray125\"/></fill>\
</fills>\
<borders count=\"4\">\
<border><left/><right/><top/><bottom/><diagonal/></border>\
<border><left/><right/><top/><bottom style=\"thin\"/><diagonal/></border>\
<border><left style=\"thin\"/><right style=\"thin\"/><top style=\"thin\"/><bottom style=\"thin\"/><diagonal/></border>\
<border><left/><right/><top style=\"thin\"/><bottom style=\"thin\"/><diagonal/></border>\
</borders>\
<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
<cellXfs count=\"19\">\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"2\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"3\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"4\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"right\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"1\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\" shrinkToFit=\"1\"/></xf>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"right\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"3\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" vertical=\"top\" wrapText=\"1\"/></xf>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"1\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"5\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"5\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" vertical=\"center\"/></xf>\
<xf numFmtId=\"0\" fontId=\"6\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
</cellXfs>\\
<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles>\
</styleSheet>";
