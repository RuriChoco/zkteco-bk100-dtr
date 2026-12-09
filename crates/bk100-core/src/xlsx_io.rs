//! Zero-dependency OOXML SpreadsheetML (.xlsx) exporter using stored ZIP entries.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::attlog::{punch_state_label, verify_mode_label, DailyDtrRow, PunchRecord};
use crate::session::UsbBackupData;
use crate::user_dat::role_label;
use crate::CoreError;

/// Export the current employee roster to an Excel (.xlsx) workbook.
pub fn export_roster_xlsx(backup: &UsbBackupData, target: &Path) -> Result<usize, CoreError> {
    let headers = [
        "Employee ID",
        "Device Name",
        "Full Legal Name",
        "Role",
        "Passcode",
        "Card #",
        "Group",
        "Biometrics",
    ];
    let rows: Vec<Vec<String>> = backup
        .users
        .iter()
        .map(|u| {
            vec![
                u.user_id.clone(),
                u.name.clone(),
                backup.effective_legal_name(u),
                role_label(u.privilege),
                u.password.clone(),
                u.card.to_string(),
                u.group.to_string(),
                backup.biometrics_summary(u.uid),
            ]
        })
        .collect();
    write_xlsx_sheet(target, "Employees", &headers, &rows)
}

/// Export daily DTR summary rows (including Overtime IN/OUT) to an Excel (.xlsx) workbook.
pub fn export_dtr_daily_xlsx(rows: &[DailyDtrRow], target: &Path) -> Result<usize, CoreError> {
    let headers = [
        "Date",
        "Employee ID",
        "Employee Name",
        "AM In",
        "AM Out",
        "PM In",
        "PM Out",
        "OT AM In",
        "OT AM Out",
        "OT PM In",
        "OT PM Out",
        "Total Hours",
        "Punches",
        "Status",
    ];
    let data: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            vec![
                r.date.clone(),
                r.employee_id.clone(),
                r.employee_name.clone(),
                r.am_in.clone(),
                r.am_out.clone(),
                r.pm_in.clone(),
                r.pm_out.clone(),
                r.ot_am_in.clone(),
                r.ot_am_out.clone(),
                r.ot_pm_in.clone(),
                r.ot_pm_out.clone(),
                r.total_hours.clone(),
                r.punch_count.to_string(),
                r.status.clone(),
            ]
        })
        .collect();
    write_xlsx_sheet(target, "Daily DTR", &headers, &data)
}

/// Export raw individual punch events to an Excel (.xlsx) workbook.
pub fn export_dtr_raw_xlsx(punches: &[PunchRecord], target: &Path) -> Result<usize, CoreError> {
    let headers = [
        "Date",
        "Time",
        "Employee ID",
        "Employee Name",
        "Punch Type",
        "Verify Mode",
        "Device ID",
        "Work Code",
    ];
    let data: Vec<Vec<String>> = punches
        .iter()
        .map(|p| {
            vec![
                p.timestamp.format("%Y-%m-%d").to_string(),
                p.timestamp.format("%H:%M:%S").to_string(),
                p.employee_id.clone(),
                p.employee_name.clone(),
                punch_state_label(p.punch_state).to_string(),
                verify_mode_label(p.verify_mode).to_string(),
                p.device_id.to_string(),
                p.work_code.to_string(),
            ]
        })
        .collect();
    write_xlsx_sheet(target, "Raw Punches", &headers, &data)
}

fn write_xlsx_sheet(
    target: &Path,
    sheet_name: &str,
    headers: &[&str],
    rows: &[Vec<String>],
) -> Result<usize, CoreError> {
    let sheet_xml = build_worksheet_xml(headers, rows);
    let workbook_xml = build_workbook_xml(sheet_name);

    let entries: Vec<(&str, Vec<u8>)> = vec![
        ("[Content_Types].xml", CONTENT_TYPES_XML.as_bytes().to_vec()),
        ("_rels/.rels", ROOT_RELS_XML.as_bytes().to_vec()),
        ("xl/workbook.xml", workbook_xml.into_bytes()),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS_XML.as_bytes().to_vec()),
        ("xl/styles.xml", STYLES_XML.as_bytes().to_vec()),
        ("xl/worksheets/sheet1.xml", sheet_xml.into_bytes()),
    ];

    let zip_bytes = build_stored_zip(&entries);
    let mut file = File::create(target).map_err(|e| {
        CoreError::Io(format!(
            "Could not create Excel file '{}': {e}.",
            target.display()
        ))
    })?;
    file.write_all(&zip_bytes).map_err(|e| {
        CoreError::Io(format!(
            "Failed writing Excel file '{}': {e}.",
            target.display()
        ))
    })?;
    file.flush()
        .map_err(|e| CoreError::Io(format!("Failed flushing Excel file: {e}")))?;

    Ok(rows.len())
}

fn build_workbook_xml(sheet_name: &str) -> String {
    let safe_name = xml_escape(sheet_name);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<sheets><sheet name=\"{safe_name}\" sheetId=\"1\" r:id=\"rId1\"/></sheets>\
</workbook>"
    )
}

fn build_worksheet_xml(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.chars().count() + 4).collect();
    for row in rows {
        for (col_idx, cell) in row.iter().enumerate() {
            if let Some(w) = widths.get_mut(col_idx) {
                let len = cell.chars().count() + 3;
                if len > *w {
                    *w = len.min(48);
                }
            }
        }
    }

    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
<cols>",
    );
    for (idx, w) in widths.iter().enumerate() {
        let col_num = idx + 1;
        out.push_str(&format!(
            "<col min=\"{col_num}\" max=\"{col_num}\" width=\"{w}\" customWidth=\"1\"/>"
        ));
    }
    out.push_str("</cols><sheetData>");

    // Header row (style 1 = bold).
    out.push_str("<row r=\"1\">");
    for (col_idx, header) in headers.iter().enumerate() {
        let cell_ref = format!("{}{}", col_letter(col_idx), 1);
        out.push_str(&format!(
            "<c r=\"{cell_ref}\" t=\"inlineStr\" s=\"1\"><is><t>{}</t></is></c>",
            xml_escape(header)
        ));
    }
    out.push_str("</row>");

    for (row_idx, row) in rows.iter().enumerate() {
        let excel_row = row_idx + 2;
        out.push_str(&format!("<row r=\"{excel_row}\">"));
        for (col_idx, val) in row.iter().enumerate() {
            let cell_ref = format!("{}{}", col_letter(col_idx), excel_row);
            let escaped = xml_escape(val);
            out.push_str(&format!(
                "<c r=\"{cell_ref}\" t=\"inlineStr\" s=\"0\"><is><t xml:space=\"preserve\">{escaped}</t></is></c>"
            ));
        }
        out.push_str("</row>");
    }

    out.push_str("</sheetData></worksheet>");
    out
}

pub(crate) fn col_letter(mut idx: usize) -> String {
    let mut letters = Vec::new();
    loop {
        let rem = idx % 26;
        letters.push((b'A' + rem as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    letters.into_iter().rev().collect()
}

pub(crate) fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Strip ASCII control chars invalid in XML 1.0 except tab/newline/CR.
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub(crate) fn build_stored_zip(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let offset = out.len() as u32;
        let sum = crc32(data);
        let size = data.len() as u32;

        // Local file header (30 bytes + filename).
        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 filename flag
        out.extend_from_slice(&0u16.to_le_bytes()); // method 0 (STORE)
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0x5984u16.to_le_bytes()); // mod date
        out.extend_from_slice(&sum.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header (46 bytes + filename).
        central_dir.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central_dir.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central_dir.extend_from_slice(&0x0800u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes()); // STORE
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0x5984u16.to_le_bytes());
        central_dir.extend_from_slice(&sum.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&size.to_le_bytes());
        central_dir.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central_dir.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central_dir);

    // End of central directory record (22 bytes).
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out
}

const CONTENT_TYPES_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
</Types>";

const ROOT_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";

const WORKBOOK_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
</Relationships>";

const STYLES_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
<fonts count=\"2\">\
<font><sz val=\"11\"/><name val=\"Calibri\"/></font>\
<font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font>\
</fonts>\
<fills count=\"2\">\
<fill><patternFill patternType=\"none\"/></fill>\
<fill><patternFill patternType=\"gray125\"/></fill>\
</fills>\
<borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders>\
<cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
<cellXfs count=\"2\">\
<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>\
<xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/>\
</cellXfs>\
<cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles>\
</styleSheet>";
