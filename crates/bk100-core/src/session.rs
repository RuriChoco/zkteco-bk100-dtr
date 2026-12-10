//! Stateful USB session management with Undo stack, preflight checks, and safe USB saving.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use bk100_env::filesystem::{find_attlog_files, find_file_case_insensitive};
use bk100_env::paths::{local_app_data_dir, local_backup_dir, local_legal_names_path_in};
use bk100_env::{run_folder_preflight, EnvPreflightReport};

use crate::attlog::{parse_attlog_file_with_legal_names, AttlogDataset};
use crate::backup_meta::{parse_backup_metadata, BackupMetadata};
use crate::biometrics::{parse_ssrface_dat, parse_template_fp10, FaceRecord, FingerprintRecord};
use crate::csv_io::{import_roster_csv, CsvImportPreview};
use crate::user_dat::{parse_user_dat, write_user_dat_safe, UserRecord, WriteReport};
use crate::validator::{validate_backup, Severity, ValidationFinding};
use crate::CoreError;

/// Loaded USB snapshot containing users, linked biometrics, metadata, and file inventory.
#[derive(Debug, Clone)]
pub struct UsbBackupData {
    pub folder: PathBuf,
    pub users: Vec<UserRecord>,
    pub legal_names: BTreeMap<String, String>,
    pub fingerprints_by_uid: BTreeMap<u16, Vec<FingerprintRecord>>,
    pub faces_by_uid: BTreeMap<u16, Vec<FaceRecord>>,
    pub backup_meta: Option<BackupMetadata>,
    pub files_found: BTreeMap<String, u64>,
    pub fp10_1_matches: Option<bool>,
    pub warnings: Vec<String>,
}

impl UsbBackupData {
    /// Stored Full Legal Name override for `user_id`, or `""` when same as Device Name.
    pub fn full_legal_name(&self, user_id: &str) -> &str {
        self.legal_names
            .get(user_id.trim())
            .map(String::as_str)
            .unwrap_or("")
    }

    /// Name used for DPWH exports and reports (stored legal name if set, otherwise Device Name).
    pub fn effective_legal_name(&self, user: &UserRecord) -> String {
        let override_name = self.full_legal_name(&user.user_id).trim();
        if override_name.is_empty() {
            user.name.clone()
        } else {
            override_name.to_string()
        }
    }
    pub fn total_fingerprints(&self) -> usize {
        self.fingerprints_by_uid.values().map(Vec::len).sum()
    }

    pub fn enrolled_face_users(&self) -> usize {
        self.faces_by_uid.len()
    }

    pub fn has_biometrics(&self, uid: u16) -> bool {
        self.fingerprints_by_uid.contains_key(&uid) || self.faces_by_uid.contains_key(&uid)
    }

    /// Return the next safe internal UID above all users, fingerprints, and face slots.
    pub fn next_safe_uid(&self) -> u16 {
        let mut used = BTreeSet::new();
        for u in &self.users {
            used.insert(u.uid);
        }
        used.extend(self.fingerprints_by_uid.keys().copied());
        used.extend(self.faces_by_uid.keys().copied());

        let max_used = used.iter().copied().max().unwrap_or(0);
        if max_used < u16::MAX {
            return max_used + 1;
        }
        (1..=u16::MAX).find(|uid| !used.contains(uid)).unwrap_or(1)
    }

    /// Suggest a clean sequential Employee ID below high admin test IDs (8000+).
    pub fn next_suggested_user_id(&self) -> String {
        let max_staff = self
            .users
            .iter()
            .filter_map(|u| u.user_id.parse::<u64>().ok())
            .filter(|&id| id < 8000)
            .max()
            .unwrap_or(0);
        let existing: BTreeSet<&str> = self.users.iter().map(|u| u.user_id.as_str()).collect();
        let mut candidate = max_staff + 1;
        while existing.contains(candidate.to_string().as_str()) {
            candidate += 1;
        }
        candidate.to_string()
    }

    /// Plain-language biometric status for non-technical operators.
    pub fn biometrics_summary(&self, uid: u16) -> String {
        let has_fp = self.fingerprints_by_uid.contains_key(&uid);
        let has_face = self.faces_by_uid.contains_key(&uid);
        match (has_fp, has_face) {
            (true, true) => "Fingerprint + Face".to_string(),
            (true, false) => "Fingerprint".to_string(),
            (false, true) => "Face".to_string(),
            (false, false) => "Not enrolled yet".to_string(),
        }
    }

    /// Detailed biometric string for the Technical Details inspector.
    pub fn biometrics_technical(&self, uid: u16) -> String {
        let fp = match self.fingerprints_by_uid.get(&uid) {
            Some(list) if !list.is_empty() => {
                let fids: Vec<String> = list.iter().map(|f| format!("F{}", f.finger_id)).collect();
                format!("{} ({})", list.len(), fids.join(", "))
            }
            _ => "None".to_string(),
        };
        let face = match self.faces_by_uid.get(&uid) {
            Some(list) if !list.is_empty() => format!("{} templates", list.len()),
            _ => "None".to_string(),
        };
        format!("FP: {fp} | Face: {face}")
    }
}

/// Load a USB root or folder into memory without modifying any files on disk.
pub fn load_usb_folder(folder: &Path) -> Result<UsbBackupData, CoreError> {
    if !folder.exists() {
        return Err(CoreError::Io(format!(
            "Folder '{}' was not found. Plug in your USB flash drive and click Select USB Drive.",
            folder.display()
        )));
    }
    if !folder.is_dir() {
        return Err(CoreError::Io(format!(
            "'{}' is not a folder. Select the root folder of your USB drive.",
            folder.display()
        )));
    }

    let root = fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
    let mut data = UsbBackupData {
        folder: root.clone(),
        users: Vec::new(),
        legal_names: BTreeMap::new(),
        fingerprints_by_uid: BTreeMap::new(),
        faces_by_uid: BTreeMap::new(),
        backup_meta: None,
        files_found: BTreeMap::new(),
        fp10_1_matches: None,
        warnings: Vec::new(),
    };

    let Some(user_path) = find_file_case_insensitive(&root, "user.dat") else {
        return Err(CoreError::Io(format!(
            "Could not find user.dat in '{}'. Run Download User Data on the BK100 Pro first, then click Refresh.",
            root.display()
        )));
    };

    let user_size = fs::metadata(&user_path).map(|m| m.len()).unwrap_or(0);
    data.files_found.insert("user.dat".to_string(), user_size);
    let (users, user_warns) = parse_user_dat(&user_path)?;
    data.users = users;
    data.warnings.extend(user_warns);

    let fp_path = find_file_case_insensitive(&root, "template.fp10");
    if let Some(fp) = &fp_path {
        let size = fs::metadata(fp).map(|m| m.len()).unwrap_or(0);
        data.files_found.insert("template.fp10".to_string(), size);
        let (fps, warns) = parse_template_fp10(fp)?;
        data.fingerprints_by_uid = fps;
        data.warnings.extend(warns);
    }

    if let Some(fp1) = find_file_case_insensitive(&root, "template.fp10.1") {
        let size = fs::metadata(&fp1).map(|m| m.len()).unwrap_or(0);
        data.files_found.insert("template.fp10.1".to_string(), size);
        if let Some(fp) = &fp_path {
            if let (Ok(b0), Ok(b1)) = (fs::read(fp), fs::read(&fp1)) {
                let matched = b0 == b1;
                data.fp10_1_matches = Some(matched);
                if !matched {
                    data.warnings
                        .push("template.fp10 and template.fp10.1 differ.".to_string());
                }
            }
        }
    }

    if let Some(face) = find_file_case_insensitive(&root, "ssrface.dat") {
        let size = fs::metadata(&face).map(|m| m.len()).unwrap_or(0);
        data.files_found.insert("ssrface.dat".to_string(), size);
        let (faces, warns) = parse_ssrface_dat(&face)?;
        data.faces_by_uid = faces;
        data.warnings.extend(warns);
    }

    let backup_candidates = [root.join("backup").join("backupdata.dat"), root.join("backupdata.dat")];
    for candidate in backup_candidates {
        if candidate.is_file() {
            let rel = candidate
                .strip_prefix(&root)
                .unwrap_or(&candidate)
                .to_string_lossy()
                .replace('\\', "/");
            let size = fs::metadata(&candidate).map(|m| m.len()).unwrap_or(0);
            data.files_found.insert(rel, size);
            data.backup_meta = parse_backup_metadata(&candidate).ok();
            break;
        }
    }

    Ok(data)
}

/// Load local Full Legal Name overrides keyed by Employee ID (`user_id`).
pub fn load_legal_names(path: &Path) -> BTreeMap<String, String> {
    let Ok(bytes) = fs::read(path) else {
        return BTreeMap::new();
    };
    let (decoded, _) = bk100_env::encoding::decode_text_lossy(&bytes);
    let normalized = bk100_env::encoding::normalize_line_endings(&decoded);
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(normalized.as_bytes());
    let mut map = BTreeMap::new();
    for rec in reader.records().flatten() {
        let id = rec.get(0).unwrap_or("").trim();
        let legal = rec.get(1).unwrap_or("").trim();
        if !id.is_empty() && !legal.is_empty() {
            map.insert(id.to_string(), legal.to_string());
        }
    }
    map
}

/// Persist Full Legal Name overrides atomically to `path` via a temp file rename.
pub fn save_legal_names(path: &Path, map: &BTreeMap<String, String>) -> Result<(), CoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            CoreError::Io(format!(
                "Could not create legal names directory '{}': {e}.",
                parent.display()
            ))
        })?;
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("legal_names.csv");
    let tmp_path = path.with_file_name(format!("{file_name}.tmp"));

    let write_res = (|| -> Result<(), CoreError> {
        let mut writer = csv::Writer::from_path(&tmp_path).map_err(|e| {
            CoreError::Io(format!(
                "Could not write temporary legal names file '{}': {e}.",
                tmp_path.display()
            ))
        })?;
        writer
            .write_record(["employee_id", "full_legal_name"])
            .map_err(|e| CoreError::Csv(format!("Failed writing legal names header: {e}")))?;
        for (id, legal) in map {
            let clean_id = id.trim();
            let clean_legal = legal.trim();
            if !clean_id.is_empty() && !clean_legal.is_empty() {
                writer
                    .write_record([clean_id, clean_legal])
                    .map_err(|e| CoreError::Csv(format!("Failed writing legal names row: {e}")))?;
            }
        }
        writer
            .flush()
            .map_err(|e| CoreError::Io(format!("Failed flushing legal names file: {e}")))?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    fs::rename(&tmp_path, path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        CoreError::Io(format!(
            "Failed replacing legal names file '{}': {e}.",
            path.display()
        ))
    })?;
    Ok(())
}

/// Normalize a legal-name map update; blank or identical-to-device values clear the override.
pub(crate) fn set_legal_name_entry(
    map: &mut BTreeMap<String, String>,
    user_id: &str,
    device_name: &str,
    full_legal_name: &str,
) {
    let key = user_id.trim();
    if key.is_empty() {
        return;
    }
    let trimmed = full_legal_name.trim();
    if trimmed.is_empty() || trimmed == device_name.trim() {
        map.remove(key);
    } else {
        map.insert(key.to_string(), trimmed.to_string());
    }
}

/// Interactive session state owned by Rust and queried by the C++ Qt 6 UI bridge.
#[derive(Debug, Default)]
pub struct AppSession {
    pub backup: Option<UsbBackupData>,
    pub is_new_database: bool,
    pub baseline_by_uid: BTreeMap<u16, [u8; 72]>,
    pub baseline_legal_names: BTreeMap<String, String>,
    pub local_legal_names_dir: Option<PathBuf>,
    pub undo_stack: Vec<(Vec<UserRecord>, BTreeMap<String, String>)>,
    pub preflight: Option<EnvPreflightReport>,
    pub last_error: Option<String>,
    pub last_csv_preview: Option<CsvImportPreview>,
    pub attlog: Option<AttlogDataset>,
    pub attlog_error: Option<String>,
}

impl AppSession {
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a session with explicit local directory for drive-UUID-prefixed legal names cache.
    pub fn with_local_legal_names_dir(dir: Option<PathBuf>) -> Self {
        Self {
            local_legal_names_dir: dir,
            ..Self::default()
        }
    }

    /// Construct a desktop session using the OS-native local Full Legal Name directory.
    pub fn with_local_storage() -> Self {
        Self::with_local_legal_names_dir(Some(local_app_data_dir()))
    }

    pub fn load_folder(&mut self, folder: &Path) -> Result<(), String> {
        let preflight = run_folder_preflight(folder);
        match load_usb_folder(folder) {
            Ok(mut data) => {
                let mut baseline = BTreeMap::new();
                for user in &data.users {
                    if let Ok(bytes) = user.to_bytes() {
                        baseline.insert(user.uid, bytes);
                    }
                }
                let usb_legal_opt = find_file_case_insensitive(&data.folder, "legal_names.csv");
                let usb_exists = usb_legal_opt.is_some();
                let usb_map = if let Some(usb_path) = &usb_legal_opt {
                    let rel = usb_path
                        .strip_prefix(&data.folder)
                        .unwrap_or(usb_path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    let size = fs::metadata(usb_path).map(|m| m.len()).unwrap_or(0);
                    data.files_found.insert(rel, size);
                    load_legal_names(usb_path)
                } else {
                    BTreeMap::new()
                };

                let (local_path_opt, local_exists, local_map) =
                    if let Some(local_dir) = &self.local_legal_names_dir {
                        let local_path = local_legal_names_path_in(local_dir, &data.folder);
                        let exists = local_path.is_file();
                        let map = if exists {
                            load_legal_names(&local_path)
                        } else {
                            BTreeMap::new()
                        };
                        (Some(local_path), exists, map)
                    } else {
                        (None, false, BTreeMap::new())
                    };

                // Reconcile USB legal_names.csv (portable) with UUID-prefixed local cache.
                data.legal_names = if usb_exists && local_exists && usb_map != local_map {
                    let local_name = local_path_opt
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("local cache");
                    data.warnings.push(format!(
                        "USB legal_names.csv differs from the local PC copy ({local_name}). Loaded the USB copy; click Save to USB Drive to sync both copies."
                    ));
                    usb_map
                } else if usb_exists {
                    usb_map
                } else if local_exists && !local_map.is_empty() {
                    let local_name = local_path_opt
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("local cache");
                    data.warnings.push(format!(
                        "USB folder is missing legal_names.csv; restored {} Full Legal Name(s) from the local PC copy ({local_name}). Click Save to USB Drive to restore the USB copy.",
                        local_map.len()
                    ));
                    local_map
                } else {
                    BTreeMap::new()
                };

                let baseline_legal = data.legal_names.clone();
                let att_files = find_attlog_files(&data.folder);
                if let Some(first_att) = att_files.first() {
                    match parse_attlog_file_with_legal_names(
                        first_att,
                        &data.users,
                        &data.legal_names,
                    ) {
                        Ok(ds) => {
                            self.attlog = Some(ds);
                            self.attlog_error = None;
                        }
                        Err(e) => {
                            self.attlog = None;
                            self.attlog_error = Some(e.to_string());
                        }
                    }
                } else {
                    self.attlog = None;
                    self.attlog_error = None;
                }
                self.backup = Some(data);
                self.is_new_database = false;
                self.baseline_by_uid = baseline;
                self.baseline_legal_names = baseline_legal;
                self.undo_stack.clear();
                self.preflight = Some(preflight);
                self.last_error = None;
                self.last_csv_preview = None;
                Ok(())
            }
            Err(err) => {
                let msg = err.to_string();
                self.backup = None;
                self.is_new_database = false;
                self.baseline_by_uid.clear();
                self.baseline_legal_names.clear();
                self.undo_stack.clear();
                self.preflight = Some(preflight);
                self.last_error = Some(msg.clone());
                self.last_csv_preview = None;
                self.attlog = None;
                self.attlog_error = None;
                Err(msg)
            }
        }
    }

    /// Start a brand-new empty user.dat database from the structured BK100 Pro template.
    pub fn create_new_database(&mut self, target_folder: Option<&Path>) -> Result<(), String> {
        let (folder, preflight) = match target_folder {
            Some(dir) if !dir.as_os_str().is_empty() => {
                if !dir.exists() || !dir.is_dir() {
                    return Err(format!(
                        "Folder '{}' was not found. Select a valid USB drive or folder.",
                        dir.display()
                    ));
                }
                let root = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
                let pre = run_folder_preflight(&root);
                (root, Some(pre))
            }
            _ => (PathBuf::new(), None),
        };

        let template = crate::user_template::UserDatTemplate::blank();
        let legal_names = BTreeMap::new();
        self.backup = Some(UsbBackupData {
            folder,
            users: template.users,
            legal_names: legal_names.clone(),
            fingerprints_by_uid: BTreeMap::new(),
            faces_by_uid: BTreeMap::new(),
            backup_meta: None,
            files_found: BTreeMap::new(),
            fp10_1_matches: None,
            warnings: Vec::new(),
        });
        self.is_new_database = true;
        self.baseline_by_uid.clear();
        self.baseline_legal_names = legal_names;
        self.undo_stack.clear();
        self.preflight = preflight;
        self.last_error = None;
        self.last_csv_preview = None;
        self.attlog = None;
        self.attlog_error = None;
        Ok(())
    }

    pub fn clear_to_empty(&mut self) {
        self.backup = None;
        self.is_new_database = false;
        self.baseline_by_uid.clear();
        self.baseline_legal_names.clear();
        self.undo_stack.clear();
        self.preflight = None;
        self.last_error = None;
        self.last_csv_preview = None;
        self.attlog = None;
        self.attlog_error = None;
    }

    pub fn load_attlog_file(&mut self, path: &Path) -> Result<(), String> {
        let (users, legal_names): (&[UserRecord], BTreeMap<String, String>) = match &self.backup {
            Some(b) => (b.users.as_slice(), b.legal_names.clone()),
            None => (&[], BTreeMap::new()),
        };
        match parse_attlog_file_with_legal_names(path, users, &legal_names) {
            Ok(ds) => {
                self.attlog = Some(ds);
                self.attlog_error = None;
                Ok(())
            }
            Err(err) => {
                let msg = err.to_string();
                self.attlog = None;
                self.attlog_error = Some(msg.clone());
                Err(msg)
            }
        }
    }

    pub fn clear_attlog(&mut self) {
        self.attlog = None;
        self.attlog_error = None;
    }

    fn sync_attlog_users(&mut self) {
        if let (Some(att), Some(backup)) = (&mut self.attlog, &self.backup) {
            att.rejoin_users_with_legal_names(&backup.users, &backup.legal_names);
        }
    }

    pub fn is_dirty(&self) -> bool {
        let Some(backup) = &self.backup else {
            return false;
        };
        if backup.users.len() != self.baseline_by_uid.len() {
            return true;
        }
        backup.users.iter().any(|u| {
            let Ok(bytes) = u.to_bytes() else {
                return true;
            };
            if self.baseline_by_uid.get(&u.uid) != Some(&bytes) {
                return true;
            }
            let cur_legal = backup.full_legal_name(&u.user_id).trim();
            let base_legal = self
                .baseline_legal_names
                .get(u.user_id.trim())
                .map(String::as_str)
                .unwrap_or("")
                .trim();
            cur_legal != base_legal
        })
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn findings(&self) -> Vec<ValidationFinding> {
        match &self.backup {
            Some(b) => validate_backup(b),
            None => Vec::new(),
        }
    }

    pub fn error_count(&self) -> usize {
        self.findings()
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.findings()
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count()
    }

    pub fn row_status(&self, row_index: usize, user: &UserRecord, findings: &[ValidationFinding]) -> String {
        let mut status = match self.baseline_by_uid.get(&user.uid) {
            None => "New".to_string(),
            Some(orig) => {
                let cur_legal = self
                    .backup
                    .as_ref()
                    .map(|b| b.full_legal_name(&user.user_id).trim())
                    .unwrap_or("");
                let base_legal = self
                    .baseline_legal_names
                    .get(user.user_id.trim())
                    .map(String::as_str)
                    .unwrap_or("")
                    .trim();
                if user.to_bytes().ok().as_ref() == Some(orig) && cur_legal == base_legal {
                    "Saved".to_string()
                } else {
                    "Edited".to_string()
                }
            }
        };

        let has_err = findings
            .iter()
            .any(|f| f.severity == Severity::Error && f.row_index == Some(row_index));
        let has_warn = findings
            .iter()
            .any(|f| f.severity == Severity::Warning && f.row_index == Some(row_index));

        if has_err {
            status.push_str(" [Error]");
        } else if has_warn {
            status.push_str(" [Warning]");
        }
        status
    }

    fn push_undo_snapshot(&mut self) {
        if let Some(backup) = &self.backup {
            self.undo_stack
                .push((backup.users.clone(), backup.legal_names.clone()));
        }
    }

    pub fn add_user(&mut self, record: UserRecord) -> Result<(), String> {
        self.add_user_with_legal_name(record, "")
    }

    pub fn add_user_with_legal_name(
        &mut self,
        record: UserRecord,
        full_legal_name: &str,
    ) -> Result<(), String> {
        let Some(backup) = &self.backup else {
            return Err("No USB folder is loaded.".to_string());
        };
        let draft_findings = crate::validator::validate_draft(backup, None, &record);
        if let Some(err) = draft_findings.iter().find(|f| f.severity == Severity::Error) {
            return Err(err.message.clone());
        }
        self.push_undo_snapshot();
        if let Some(backup) = &mut self.backup {
            set_legal_name_entry(
                &mut backup.legal_names,
                &record.user_id,
                &record.name,
                full_legal_name,
            );
            backup.users.push(record);
        }
        self.sync_attlog_users();
        Ok(())
    }

    pub fn edit_user(&mut self, original_uid: u16, record: UserRecord) -> Result<(), String> {
        let existing_legal = self
            .backup
            .as_ref()
            .and_then(|b| {
                b.users
                    .iter()
                    .find(|u| u.uid == original_uid)
                    .map(|u| b.full_legal_name(&u.user_id).to_string())
            })
            .unwrap_or_default();
        self.edit_user_with_legal_name(original_uid, record, &existing_legal)
    }

    pub fn edit_user_with_legal_name(
        &mut self,
        original_uid: u16,
        record: UserRecord,
        full_legal_name: &str,
    ) -> Result<(), String> {
        let Some(backup) = &self.backup else {
            return Err("No USB folder is loaded.".to_string());
        };
        if original_uid != record.uid {
            return Err("Internal UID cannot be changed for an existing employee.".to_string());
        }
        let draft_findings = crate::validator::validate_draft(backup, Some(original_uid), &record);
        if let Some(err) = draft_findings.iter().find(|f| f.severity == Severity::Error) {
            return Err(err.message.clone());
        }
        let Some(idx) = backup.users.iter().position(|u| u.uid == original_uid) else {
            return Err(format!("Employee with internal UID {original_uid} was not found."));
        };
        let old_id = backup.users[idx].user_id.trim().to_string();
        self.push_undo_snapshot();
        if let Some(backup) = &mut self.backup {
            if old_id != record.user_id.trim() {
                backup.legal_names.remove(&old_id);
            }
            set_legal_name_entry(
                &mut backup.legal_names,
                &record.user_id,
                &record.name,
                full_legal_name,
            );
            backup.users[idx] = record;
        }
        self.sync_attlog_users();
        Ok(())
    }

    pub fn remove_user(&mut self, uid: u16) -> Result<(), String> {
        let Some(backup) = &self.backup else {
            return Err("No USB folder is loaded.".to_string());
        };
        let Some(idx) = backup.users.iter().position(|u| u.uid == uid) else {
            return Err(format!("Employee with internal UID {uid} was not found."));
        };
        self.push_undo_snapshot();
        if let Some(backup) = &mut self.backup {
            let removed = backup.users.remove(idx);
            backup.legal_names.remove(removed.user_id.trim());
        }
        self.sync_attlog_users();
        Ok(())
    }

    /// Remove multiple employees in one atomic Undo step.
    pub fn remove_users(&mut self, uids: &[u16]) -> Result<usize, String> {
        let Some(backup) = &self.backup else {
            return Err("No USB folder is loaded.".to_string());
        };
        if uids.is_empty() {
            return Err("Select at least one employee to remove.".to_string());
        }
        let target_set: BTreeSet<u16> = uids.iter().copied().collect();
        let removed_count = backup
            .users
            .iter()
            .filter(|u| target_set.contains(&u.uid))
            .count();
        if removed_count == 0 {
            return Err("None of the selected employees were found.".to_string());
        }
        self.push_undo_snapshot();
        if let Some(backup) = &mut self.backup {
            for u in &backup.users {
                if target_set.contains(&u.uid) {
                    backup.legal_names.remove(u.user_id.trim());
                }
            }
            backup.users.retain(|u| !target_set.contains(&u.uid));
        }
        self.sync_attlog_users();
        Ok(removed_count)
    }

    pub fn undo(&mut self) -> bool {
        let Some((prev_users, prev_legal)) = self.undo_stack.pop() else {
            return false;
        };
        if let Some(backup) = &mut self.backup {
            backup.users = prev_users;
            backup.legal_names = prev_legal;
            self.sync_attlog_users();
            true
        } else {
            false
        }
    }

    pub fn preview_csv(&mut self, csv_path: &Path) -> Result<CsvImportPreview, String> {
        let Some(backup) = &self.backup else {
            return Err("Load a USB drive or folder before importing a CSV file.".to_string());
        };
        let preview = import_roster_csv(csv_path, backup).map_err(|e| e.to_string())?;
        self.last_csv_preview = Some(preview.clone());
        Ok(preview)
    }

    pub fn commit_last_csv(&mut self) -> Result<usize, String> {
        let Some(preview) = self.last_csv_preview.take() else {
            return Err("No CSV import preview is ready.".to_string());
        };
        if preview.error_count > 0 {
            return Err("Fix CSV row errors before importing.".to_string());
        }
        if preview
            .findings
            .iter()
            .any(|f| f.severity == Severity::Error)
        {
            return Err("Resolve duplicate or invalid employee rows before importing.".to_string());
        }
        self.push_undo_snapshot();
        let count = preview.added_count + preview.updated_count;
        if let Some(backup) = &mut self.backup {
            backup.users = preview.merged_users;
            backup.legal_names = preview.merged_legal_names;
        }
        self.sync_attlog_users();
        Ok(count)
    }

    pub fn save_to_usb(&mut self, target_dir: Option<&Path>) -> Result<WriteReport, String> {
        let Some(backup) = &self.backup else {
            return Err("No USB folder is loaded.".to_string());
        };
        let findings = validate_backup(backup);
        if let Some(err) = findings.iter().find(|f| f.severity == Severity::Error) {
            return Err(format!("Cannot save until conflicts are fixed: {}", err.message));
        }

        let dest = match target_dir {
            Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
            _ if !backup.folder.as_os_str().is_empty() => backup.folder.clone(),
            _ => {
                return Err(
                    "Choose a destination USB drive or folder to save the new user.dat file."
                        .to_string(),
                );
            }
        };
        let backup_dir = local_backup_dir();
        let report =
            write_user_dat_safe(&backup.users, &dest, &backup_dir).map_err(|e| e.to_string())?;

        let usb_legal_path = find_file_case_insensitive(&dest, "legal_names.csv")
            .unwrap_or_else(|| dest.join("legal_names.csv"));
        let local_legal_path = self
            .local_legal_names_dir
            .as_deref()
            .map(|dir| local_legal_names_path_in(dir, &dest));

        if !backup.legal_names.is_empty()
            || usb_legal_path.is_file()
            || local_legal_path.as_ref().is_some_and(|p| p.is_file())
        {
            save_legal_names(&usb_legal_path, &backup.legal_names).map_err(|e| e.to_string())?;
            if let Some(local_p) = &local_legal_path {
                save_legal_names(local_p, &backup.legal_names).map_err(|e| e.to_string())?;
            }
        }
        let updated_legal = backup.legal_names.clone();

        // Update baseline when saving back to the open folder or saving a new database for the first time.
        let adopt_folder = backup.folder.as_os_str().is_empty()
            || fs::canonicalize(&dest).ok() == fs::canonicalize(&backup.folder).ok();
        if adopt_folder {
            let mut new_base = BTreeMap::new();
            for u in &backup.users {
                if let Ok(bytes) = u.to_bytes() {
                    new_base.insert(u.uid, bytes);
                }
            }
            self.baseline_by_uid = new_base;
            self.baseline_legal_names = updated_legal;
            self.is_new_database = false;
            if let Some(b) = &mut self.backup {
                b.folder = fs::canonicalize(&dest).unwrap_or_else(|_| dest.clone());
                b.files_found
                    .insert("user.dat".to_string(), report.byte_len as u64);
                if usb_legal_path.is_file() {
                    let size = fs::metadata(&usb_legal_path).map(|m| m.len()).unwrap_or(0);
                    let rel = usb_legal_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("legal_names.csv")
                        .to_string();
                    b.files_found.insert(rel, size);
                }
                b.warnings.retain(|w| !w.contains("legal_names.csv"));
            }
            self.preflight = Some(run_folder_preflight(&dest));
        }

        Ok(report)
    }
}
