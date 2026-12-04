//! Text encoding normalization and BK100 Pro byte-limit checks.

/// Result of checking a text field against device buffer constraints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextCheck {
    pub field: String,
    pub byte_len: usize,
    pub max_bytes: usize,
    pub exceeds_limit: bool,
    pub is_ascii: bool,
}

/// Remove a leading UTF-8 BOM often added by Windows Excel CSV exports.
pub fn strip_utf8_bom(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

/// Normalize CRLF and bare CR line endings to LF before CSV parsing.
pub fn normalize_line_endings(text: &str) -> String {
    if !text.contains('\r') {
        return text.to_string();
    }
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// Decode bytes as UTF-8 (stripping any BOM), falling back to Latin-1 if invalid UTF-8 is found.
/// Returns the decoded text and `true` when Latin-1 fallback was required.
pub fn decode_text_lossy(raw: &[u8]) -> (String, bool) {
    let bytes = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(raw);
    match std::str::from_utf8(bytes) {
        Ok(valid) => (strip_utf8_bom(valid).to_string(), false),
        Err(_) => {
            let decoded: String = bytes.iter().map(|&b| b as char).collect();
            (strip_utf8_bom(&decoded).to_string(), true)
        }
    }
}

/// Check UTF-8 byte length and ASCII status for a fixed-width device buffer.
pub fn check_device_text(field: &str, value: &str, max_bytes: usize) -> TextCheck {
    let byte_len = value.len();
    TextCheck {
        field: field.to_string(),
        byte_len,
        max_bytes,
        exceeds_limit: byte_len > max_bytes,
        is_ascii: value.is_ascii(),
    }
}
