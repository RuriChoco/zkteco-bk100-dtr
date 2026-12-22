//! Pure Rust domain logic and USB hardware codecs for ZKTeco BK100 Pro.

pub mod attlog;
pub mod backup_meta;
pub mod biometrics;
pub mod config;
pub mod csv_io;
pub mod dpwh_dtr;
pub mod dpwh_dtr_assets;
pub mod session;
pub mod user_dat;
pub mod user_template;
pub mod validator;
pub mod xlsx_io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    BinaryFormat(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Csv(String),
}

#[cfg(test)]
mod tests {
    use crate::csv_io::{export_roster_csv, import_roster_csv, CsvRowAction};
    use crate::session::{load_usb_folder, AppSession};
    use crate::user_dat::{parse_user_dat, serialize_user_dat, write_user_dat_safe, UserRecord, USER_RECORD_SIZE};
    use crate::validator::{validate_backup, Severity};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEST_SEQ: AtomicUsize = AtomicUsize::new(1);

    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("fixtures")
    }

    fn make_temp_dir(label: &str) -> PathBuf {
        let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "bk100_core_test_{}_{}_{}",
            label,
            std::process::id(),
            seq
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn exact_bit_for_bit_parity_on_216_and_288_user_dat() {
        let fixtures = fixtures_dir();
        let orig_216 = fs::read(fixtures.join("user.dat")).expect("read 216-byte fixture");
        assert_eq!(orig_216.len(), 216);

        let backup = load_usb_folder(&fixtures).expect("load fixtures");
        assert_eq!(backup.users.len(), 3);
        assert_eq!(backup.total_fingerprints(), 3);
        assert_eq!(backup.fp10_1_matches, Some(true));
        assert_eq!(backup.enrolled_face_users(), 2);
        assert_eq!(
            backup.backup_meta.as_ref().map(|m| m.device_serial.as_str()),
            Some("BK100TEST0001")
        );

        let reserialized = serialize_user_dat(&backup.users).expect("serialize 3 users");
        assert_eq!(reserialized, orig_216);

        // Recreate a 4th employee matching the verified 72-byte hardware record layout.
        let orig_288 =
            fs::read(fixtures.join("user_4users_synthetic.dat")).expect("read 288-byte fixture");
        assert_eq!(orig_288.len(), 288);

        let mut users_4 = backup.users.clone();
        users_4.push(UserRecord {
            uid: 4,
            privilege: 0,
            password: "12345678".to_string(),
            name: "Test Unit".to_string(),
            card: 0,
            group: 1,
            timezones: [0, 0, 0, 0],
            user_id: "2".to_string(),
        });
        let reserialized_4 = serialize_user_dat(&users_4).expect("serialize 4 users");
        assert_eq!(reserialized_4, orig_288);
    }

    #[test]
    fn conflict_checks_catch_duplicates_overflows_and_orphans() {
        let mut backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let clean = validate_backup(&backup);
        assert!(!clean.iter().any(|f| f.severity != Severity::Pass));

        backup.users.push(UserRecord {
            uid: 1,
            privilege: 0,
            password: "123456789".to_string(), // > 8 bytes
            name: "This Employee Name Exceeds Twenty Three Bytes".to_string(),
            card: 4444,
            group: 1,
            timezones: [0, 0, 0, 0],
            user_id: "9999".to_string(), // duplicate PIN2
        });
        backup.users.push(UserRecord {
            uid: 5,
            privilege: 0,
            password: String::new(),
            name: "Card Dup".to_string(),
            card: 4444, // duplicate card
            group: 1,
            timezones: [0, 0, 0, 0],
            user_id: "0001".to_string(), // leading-zero collision with "1"
        });
        // Remove uid=2 to trigger orphan fingerprint warning
        backup.users.retain(|u| u.uid != 2);

        let codes: Vec<String> = validate_backup(&backup)
            .into_iter()
            .map(|f| f.code)
            .collect();
        assert!(codes.contains(&"DUPLICATE_UID".to_string()));
        assert!(codes.contains(&"DUPLICATE_USER_ID".to_string()));
        assert!(codes.contains(&"DUPLICATE_CARD".to_string()));
        assert!(codes.contains(&"PASSWORD_TOO_LONG".to_string()));
        assert!(codes.contains(&"NAME_TOO_LONG".to_string()));
        assert!(codes.contains(&"LEADING_ZERO_COLLISION".to_string()));
        assert!(codes.contains(&"ORPHAN_FINGERPRINT".to_string()));
    }

    #[test]
    fn safe_write_stores_bak_locally_not_on_usb_root() {
        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let usb_dir = make_temp_dir("usb_root");
        let local_bak_dir = make_temp_dir("local_bak");

        // First write creates user.dat at USB root.
        let r1 = write_user_dat_safe(&backup.users, &usb_dir, &local_bak_dir).expect("write 1");
        assert!(r1.backup_path.is_none());
        assert_eq!(r1.byte_len, 3 * USER_RECORD_SIZE);

        // Second write adds a 4th user, saves .bak into local_bak_dir ONLY.
        let mut users = backup.users.clone();
        users.push(UserRecord {
            uid: backup.next_safe_uid(),
            privilege: 0,
            password: String::new(),
            name: "Maria Santos".to_string(),
            card: 0,
            group: 1,
            timezones: [0, 0, 0, 0],
            user_id: "1001".to_string(),
        });
        let r2 = write_user_dat_safe(&users, &usb_dir, &local_bak_dir).expect("write 2");
        assert!(r2.backup_path.as_ref().is_some_and(|p| p.starts_with(&local_bak_dir)));

        // Verify zero .bak or .tmp files remain in usb_dir.
        let usb_entries: Vec<String> = fs::read_dir(&usb_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(usb_entries, vec!["user.dat".to_string()]);

        let (reloaded, warns) = parse_user_dat(&usb_dir.join("user.dat")).expect("reparse");
        assert!(warns.is_empty());
        assert_eq!(reloaded.len(), 4);
        assert_eq!(reloaded[3].name, "Maria Santos");

        let _ = fs::remove_dir_all(&usb_dir);
        let _ = fs::remove_dir_all(&local_bak_dir);
    }

    #[test]
    fn csv_import_with_bom_crlf_updates_existing_and_undo_works() {
        let temp = make_temp_dir("csv_undo");
        let csv_path = temp.join("roster.csv");
        // UTF-8 BOM + CRLF from Windows Excel: updates ID 1 (keeps uid=3!) and adds ID 1002.
        let mut csv_bytes = vec![0xEF, 0xBB, 0xBF];
        csv_bytes.extend_from_slice(
            b"employee_id,name,role,password\r\n1,D Updated,Super Admin,5678\r\n1002,Ana Reyes,Employee,\r\n",
        );
        fs::write(&csv_path, csv_bytes).expect("write csv");

        let mut session = AppSession::new();
        session.load_folder(&fixtures_dir()).expect("load fixtures");
        assert!(!session.is_dirty());

        let preview = session.preview_csv(&csv_path).expect("preview csv");
        assert_eq!(preview.updated_count, 1);
        assert_eq!(preview.added_count, 1);
        assert_eq!(preview.error_count, 0);
        assert_eq!(preview.rows[0].action, CsvRowAction::Update);
        assert_eq!(preview.rows[0].uid, Some(3));
        assert_eq!(preview.rows[1].action, CsvRowAction::Add);
        assert_eq!(preview.rows[1].uid, Some(4));

        let applied = session.commit_last_csv().expect("commit csv");
        assert_eq!(applied, 2);
        assert!(session.is_dirty());
        assert!(session.can_undo());

        let users = &session.backup.as_ref().unwrap().users;
        assert_eq!(users.len(), 4);
        assert_eq!(users[2].uid, 3);
        assert_eq!(users[2].name, "D Updated");
        assert_eq!(users[2].privilege, 14);

        let exported_csv = temp.join("exported.csv");
        let exported_count =
            export_roster_csv(session.backup.as_ref().unwrap(), &exported_csv).expect("export csv");
        assert_eq!(exported_count, 4);
        assert!(fs::read_to_string(&exported_csv).unwrap().contains("Ana Reyes"));

        assert!(session.undo());
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 3);
        assert!(!session.is_dirty());

        // Also test import_roster_csv error row handling directly.
        let bad_csv = temp.join("bad.csv");
        fs::write(&bad_csv, "employee_id,name\n,Missing ID\n").unwrap();
        let bad_preview =
            import_roster_csv(&bad_csv, session.backup.as_ref().unwrap()).expect("bad csv preview");
        assert_eq!(bad_preview.error_count, 1);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn attlog_parses_variants_flags_anomalies_and_exports_csv() {
        use crate::attlog::{
            analyze_dtr, export_dtr_daily_csv, export_dtr_raw_csv, parse_attlog_file,
        };
        use chrono::NaiveDate;

        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let sample_path = fixtures_dir().join("phase2").join("sample_attlog.dat");
        let ds = parse_attlog_file(&sample_path, &backup.users).expect("parse sample attlog");
        assert_eq!(ds.punches.len(), 14);
        assert!(ds.parse_warnings.is_empty());

        let report = analyze_dtr(&ds, None, None, "", false);
        // 5 (date, employee_id) pairs across 2026-12-01 and 2026-12-02.
        assert_eq!(report.daily_rows.len(), 5);

        // Day 1 ID 1 ("Sample User"): 4 punches -> AM In/Out + PM In/Out, Complete.
        let r_id1 = &report.daily_rows[0];
        assert_eq!(r_id1.employee_id, "1");
        assert_eq!(r_id1.employee_name, "Sample User");
        assert_eq!(r_id1.am_in, "07:55:10");
        assert_eq!(r_id1.am_out, "12:02:15");
        assert_eq!(r_id1.pm_in, "12:58:40");
        assert_eq!(r_id1.pm_out, "17:04:05");
        assert_eq!(r_id1.status, "Complete");
        assert!(!r_id1.has_issue);

        // Day 2 ID 9999: 5 raw punches with rapid duplicate within 35s -> collapsed to 4 punches, flagged Duplicate tap.
        let r_9999 = report
            .daily_rows
            .iter()
            .find(|r| r.employee_id == "9999")
            .expect("9999 row");
        assert_eq!(r_9999.punch_count, 5);
        assert!(r_9999.has_issue);
        assert!(r_9999.status.contains("Duplicate tap"));

        // Day 2 ID 8888: 1 punch -> Missing IN/OUT.
        let r_8888 = report
            .daily_rows
            .iter()
            .find(|r| r.employee_id == "8888")
            .expect("8888 row");
        assert!(r_8888.has_issue);
        assert!(r_8888.status.contains("Missing IN/OUT"));
        assert!(r_8888.total_hours.is_empty());

        // Day 2 ID 7777: unknown employee -> Unknown ID, 9.00 hours.
        let r_7777 = report
            .daily_rows
            .iter()
            .find(|r| r.employee_id == "7777")
            .expect("7777 row");
        assert!(r_7777.has_issue);
        assert!(r_7777.status.contains("Unknown ID"));
        assert_eq!(r_7777.total_hours, "9.00");

        let issues_only = analyze_dtr(&ds, None, None, "", true);
        // Against 3-user fixtures/user.dat, IDs 2 and 7777 are unmapped, 9999 has duplicate tap, and 8888 has 1 punch.
        assert_eq!(issues_only.daily_rows.len(), 4);

        // Export both CSV reports + test Variant B (split date/time + BOM + CRLF + bad year).
        let temp = make_temp_dir("attlog_test");
        let daily_csv = temp.join("dtr_daily.csv");
        let raw_csv = temp.join("dtr_raw.csv");
        assert_eq!(
            export_dtr_daily_csv(&report.daily_rows, &daily_csv).expect("daily csv"),
            5
        );
        assert_eq!(
            export_dtr_raw_csv(&report.filtered_punches, &raw_csv).expect("raw csv"),
            14
        );
        assert!(fs::read_to_string(&daily_csv)
            .unwrap()
            .contains("date,employee_id,employee_name,am_in,am_out,pm_in,pm_out,ot_am_in,ot_am_out,ot_pm_in,ot_pm_out,total_hours"));
        assert!(fs::read_to_string(&raw_csv)
            .unwrap()
            .contains("Face"));

        let mut variant_b = vec![0xEF, 0xBB, 0xBF];
        variant_b.extend_from_slice(
            b"1\t2000-01-01\t08:00:00\t0\t1\t0\r\n1\t2000-01-01\t17:00:00\t1\t1\t0\r\n",
        );
        let var_b_path = temp.join("split_attlog.dat");
        fs::write(&var_b_path, variant_b).unwrap();
        let ds_b = parse_attlog_file(&var_b_path, &backup.users).expect("parse variant B");
        assert_eq!(ds_b.punches.len(), 2);
        let rep_b = analyze_dtr(
            &ds_b,
            Some(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()),
            Some(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap()),
            "1",
            false,
        );
        assert!(rep_b.issues.iter().any(|i| i.code == "INVALID_YEAR"));

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn config_checks_verify_backup_and_policies() {
        use crate::config::{evaluate_config, export_diagnostic_report};

        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let meta = backup.backup_meta.as_ref().expect("backup metadata");
        assert_eq!(meta.device_serial, "BK100TEST0001");
        assert_eq!(meta.inner_label, "backupdata.dat");
        assert_eq!(meta.payload_bytes, 96);

        let report = evaluate_config(&backup, None, None);
        assert!(report.backup_present);
        assert_eq!(report.capacity.fp_count, 3);
        assert_eq!(report.capacity.face_users, 2);
        assert_eq!(report.roles.employees, 3);
        assert_eq!(report.roles.super_admins, 0);
        assert!(report.checks.iter().any(|c| c.code == "BACKUP_ARCHIVE_OK"));
        assert!(report.checks.iter().any(|c| c.code == "NO_ADMIN_ACCOUNT"));
        assert!(report.checks.iter().any(|c| c.code == "UNNAMED_EMPLOYEES"));
        assert!(report.checks.iter().any(|c| c.code == "GROUPS_AND_TZ_STANDARD"));

        // Add Super Admin with non-default group & custom timezones -> policy flags flip cleanly.
        let mut modified = backup.clone();
        modified.users.push(UserRecord {
            uid: 4,
            privilege: 14,
            password: "123456".to_string(),
            name: "IT Admin".to_string(),
            card: 0,
            group: 2,
            timezones: [1, 0, 0, 0],
            user_id: "100".to_string(),
        });
        let rep2 = evaluate_config(&modified, None, None);
        assert!(rep2.checks.iter().any(|c| c.code == "ADMIN_COVERAGE_OK"));
        assert!(rep2.checks.iter().any(|c| c.code == "NON_DEFAULT_GROUP"));
        assert!(rep2.checks.iter().any(|c| c.code == "CUSTOM_TIMEZONES"));

        let temp = make_temp_dir("config_diag");
        let out_txt = temp.join("diag.txt");
        export_diagnostic_report(&report, "/tmp/bk100", &out_txt).expect("export diag");
        let body = fs::read_to_string(&out_txt).unwrap();
        assert!(body.contains("BK100TEST0001"));
        assert!(body.contains("NO_ADMIN_ACCOUNT") || body.contains("No Super Admin"));

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn attlog_handles_explicit_and_six_punch_overtime_and_exports_xlsx() {
        use crate::attlog::{analyze_dtr, parse_attlog_file};
        use crate::csv_io::export_roster_csv_template;
        use crate::xlsx_io::{export_dtr_daily_xlsx, export_dtr_raw_xlsx, export_roster_xlsx};

        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let temp = make_temp_dir("ot_xlsx");
        let ot_path = temp.join("ot_attlog.dat");
        // ID 1 uses explicit evening OT-In (state 4) and OT-Out (state 5) -> OT PM In/Out.
        // ID 9999 has 6 regular punches (AM, PM, plus evening OT without OT key) -> OT PM In/Out.
        // ID 8888 works a full Saturday OT day using 4 OT punches -> OT AM In/Out + OT PM In/Out (8.00 hrs, excluding lunch).
        let payload = "\
1\t2026-12-03 08:00:00\t1\t0\t15\t0\n\
1\t2026-12-03 12:00:00\t1\t1\t15\t0\n\
1\t2026-12-03 13:00:00\t1\t0\t15\t0\n\
1\t2026-12-03 17:00:00\t1\t1\t15\t0\n\
1\t2026-12-03 17:30:00\t1\t4\t15\t0\n\
1\t2026-12-03 19:30:00\t1\t5\t15\t0\n\
9999\t2026-12-03 08:00:00\t1\t0\t1\t0\n\
9999\t2026-12-03 12:00:00\t1\t1\t1\t0\n\
9999\t2026-12-03 13:00:00\t1\t0\t1\t0\n\
9999\t2026-12-03 17:00:00\t1\t1\t1\t0\n\
9999\t2026-12-03 18:00:00\t1\t0\t1\t0\n\
9999\t2026-12-03 20:00:00\t1\t1\t1\t0\n\
8888\t2026-12-05 08:00:00\t1\t4\t1\t0\n\
8888\t2026-12-05 12:00:00\t1\t5\t1\t0\n\
8888\t2026-12-05 13:00:00\t1\t4\t1\t0\n\
8888\t2026-12-05 17:00:00\t1\t5\t1\t0\n";
        fs::write(&ot_path, payload).unwrap();

        let ds = parse_attlog_file(&ot_path, &backup.users).expect("parse ot attlog");
        let report = analyze_dtr(&ds, None, None, "", false);
        assert_eq!(report.daily_rows.len(), 3);

        let r1 = &report.daily_rows[0];
        assert!(r1.ot_am_in.is_empty());
        assert!(r1.ot_am_out.is_empty());
        assert_eq!(r1.ot_pm_in, "17:30:00");
        assert_eq!(r1.ot_pm_out, "19:30:00");
        assert_eq!(r1.total_hours, "10.00");
        assert!(!r1.has_issue);

        let r2 = &report.daily_rows[1];
        assert!(r2.ot_am_in.is_empty());
        assert!(r2.ot_am_out.is_empty());
        assert_eq!(r2.ot_pm_in, "18:00:00");
        assert_eq!(r2.ot_pm_out, "20:00:00");
        assert_eq!(r2.total_hours, "10.00");
        assert!(!r2.has_issue);

        let r3 = &report.daily_rows[2];
        assert_eq!(r3.employee_id, "8888");
        assert_eq!(r3.ot_am_in, "08:00:00");
        assert_eq!(r3.ot_am_out, "12:00:00");
        assert_eq!(r3.ot_pm_in, "13:00:00");
        assert_eq!(r3.ot_pm_out, "17:00:00");
        assert_eq!(r3.total_hours, "8.00");
        assert!(!r3.has_issue);

        let tmpl = temp.join("template.csv");
        export_roster_csv_template(&tmpl).expect("template csv");
        assert_eq!(
            fs::read_to_string(&tmpl).unwrap().trim(),
            "employee_id,name,full_legal_name,role,password,card,group"
        );

        let roster_xlsx = temp.join("roster.xlsx");
        let daily_xlsx = temp.join("daily.xlsx");
        let raw_xlsx = temp.join("raw.xlsx");
        let dpwh_ot_xlsx = temp.join("dpwh_ot.xlsx");
        assert_eq!(export_roster_xlsx(&backup, &roster_xlsx).expect("roster xlsx"), 3);
        assert_eq!(
            export_dtr_daily_xlsx(&report.daily_rows, &daily_xlsx).expect("daily xlsx"),
            3
        );
        assert_eq!(
            export_dtr_raw_xlsx(&report.filtered_punches, &raw_xlsx).expect("raw xlsx"),
            16
        );
        assert_eq!(
            crate::dpwh_dtr::export_dpwh_dtr_xlsx(&report.daily_rows, &dpwh_ot_xlsx)
                .expect("dpwh ot xlsx"),
            3
        );
        let dpwh_text = String::from_utf8_lossy(&fs::read(&dpwh_ot_xlsx).unwrap()).into_owned();
        assert!(dpwh_text.contains("FFC00000"));
        assert!(dpwh_text.contains("<mergeCell ref=\"B19:E19\"/>"));
        assert!(dpwh_text.contains("<mergeCell ref=\"B25:E25\"/>"));
        assert!(dpwh_text.contains("<c r=\"B19\" t=\"inlineStr\" s=\"18\"><is><t xml:space=\"preserve\">SUNDAY</t></is></c>"));
        assert!(dpwh_text.contains("<c r=\"B25\" t=\"inlineStr\" s=\"18\"><is><t xml:space=\"preserve\">SATURDAY</t></is></c>"));
        // Remarks column must never be filled digitally.
        assert!(!dpwh_text.contains("OT AM"));
        assert!(!dpwh_text.contains("OT PM"));
        assert!(!dpwh_text.contains("<c r=\"G16\" t=\"inlineStr\""));
        assert!(!dpwh_text.contains("<c r=\"G18\" t=\"inlineStr\""));
        assert!(!dpwh_text.contains("<c r=\"G19\" t=\"inlineStr\""));

        // Verify worked Saturday (employee 8888 on 2026-12-05 -> row 18) formats as plain normal day.
        let dpwh_emp8888_xlsx = temp.join("dpwh_emp8888.xlsx");
        assert_eq!(
            crate::dpwh_dtr::export_dpwh_dtr_xlsx(&report.daily_rows[2..3], &dpwh_emp8888_xlsx)
                .expect("dpwh emp 8888 xlsx"),
            1
        );
        let emp8888_text =
            String::from_utf8_lossy(&fs::read(&dpwh_emp8888_xlsx).unwrap()).into_owned();
        assert!(!emp8888_text.contains("<mergeCell ref=\"B18:E18\"/>"));
        assert!(emp8888_text.contains("<c r=\"B18\" t=\"inlineStr\" s=\"10\"><is><t xml:space=\"preserve\">08:00</t></is></c>"));
        assert!(emp8888_text.contains("<c r=\"C18\" t=\"inlineStr\" s=\"10\"><is><t xml:space=\"preserve\">12:00</t></is></c>"));
        assert!(emp8888_text.contains("<c r=\"D18\" t=\"inlineStr\" s=\"10\"><is><t xml:space=\"preserve\">01:00</t></is></c>"));
        assert!(emp8888_text.contains("<c r=\"E18\" t=\"inlineStr\" s=\"10\"><is><t xml:space=\"preserve\">05:00</t></is></c>"));
        assert!(emp8888_text.contains("<mergeCell ref=\"B19:E19\"/>"));

        for p in [&roster_xlsx, &daily_xlsx, &raw_xlsx] {
            let bytes = fs::read(p).expect("read xlsx");
            assert!(bytes.starts_with(b"PK\x03\x04"));
            let text = String::from_utf8_lossy(&bytes);
            assert!(text.contains("xl/worksheets/sheet1.xml"));
            assert!(text.contains("xl/workbook.xml"));
        }

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn structured_user_template_creates_new_user_dat_and_bulk_remove_undoes_cleanly() {
        use crate::user_dat::{PRIVILEGE_EMPLOYEE, PRIVILEGE_SUPER_ADMIN};
        use crate::user_template::{
            schema_total_bytes, UserDatTemplate, USER_DAT_TEMPLATE_JSON,
        };

        assert_eq!(schema_total_bytes(), USER_RECORD_SIZE);
        assert!(USER_DAT_TEMPLATE_JSON.contains("<HB8s24sIB8s24s"));

        // Reconstruct fixtures/user.dat from UserDatTemplate and assert bit-for-bit parity.
        let mut tmpl = UserDatTemplate::blank();
        tmpl.push_employee("9999", "", PRIVILEGE_EMPLOYEE, "", 0).unwrap();
        tmpl.push_employee("8888", "", PRIVILEGE_EMPLOYEE, "", 0).unwrap();
        tmpl.push_employee("1", "Sample User", PRIVILEGE_EMPLOYEE, "", 0).unwrap();
        let built = tmpl.to_bytes().expect("serialize template");
        let fixture = fs::read(fixtures_dir().join("user.dat")).expect("read fixture");
        assert_eq!(built, fixture);

        // Start a brand-new database in AppSession, add 3 users, bulk-remove 2, undo, and save.
        let temp = make_temp_dir("new_user_dat");
        let mut session = AppSession::new();
        session.create_new_database(None).expect("create blank db");
        assert!(session.is_new_database);
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 0);

        let mut admin_rec =
            UserDatTemplate::new_record(1, "101", "Alice Cruz", PRIVILEGE_SUPER_ADMIN);
        admin_rec.password = "246810".to_string();
        session.add_user(admin_rec).unwrap();
        session
            .add_user(UserDatTemplate::new_record(2, "102", "Bob Reyes", PRIVILEGE_EMPLOYEE))
            .unwrap();
        session
            .add_user(UserDatTemplate::new_record(3, "103", "Cara Lim", PRIVILEGE_EMPLOYEE))
            .unwrap();
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 3);

        let removed = session.remove_users(&[2, 3]).expect("bulk remove");
        assert_eq!(removed, 2);
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 1);
        assert!(session.undo());
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 3);

        let report = session.save_to_usb(Some(&temp)).expect("save new user.dat");
        assert_eq!(report.record_count, 3);
        assert_eq!(report.byte_len, 3 * USER_RECORD_SIZE);
        assert!(!session.is_new_database);
        assert!(!session.is_dirty());

        let (reloaded, warns) = parse_user_dat(&temp.join("user.dat")).expect("reparse");
        assert!(warns.is_empty());
        assert_eq!(reloaded[0].privilege, PRIVILEGE_SUPER_ADMIN);
        assert_eq!(reloaded[1].privilege, PRIVILEGE_EMPLOYEE);

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn embedded_dpwh_dtr_base64_matches_asset_and_generates_compliant_xlsx() {
        use crate::attlog::{analyze_dtr, parse_attlog_file};
        use crate::dpwh_dtr::{
            compute_dpwh_undertime_minutes, embedded_bagong_pilipinas_png, embedded_dpwh_seal_png,
            embedded_dtr_template_xls, export_dpwh_dtr_xlsx, export_dpwh_template_xls,
        };
        use chrono::NaiveDate;

        // Verify Base64-embedded dtr.xls matches assets/xlsx/dtr.xls bit-for-bit.
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let disk_xls = fs::read(repo_root.join("assets").join("xlsx").join("dtr.xls"))
            .expect("read assets/xlsx/dtr.xls");
        let decoded_xls = embedded_dtr_template_xls().expect("decode base64 dtr.xls");
        assert_eq!(decoded_xls, disk_xls);

        let seal_png = embedded_dpwh_seal_png().expect("decode base64 dpwh seal");
        assert!(seal_png.starts_with(b"\x89PNG\r\n\x1a\n"));

        let disk_bp = fs::read(
            repo_root
                .join("assets")
                .join("bagong-lipunan")
                .join("BAGONG-PILIPINAS-LOGO-1-1.png"),
        )
        .expect("read BAGONG-PILIPINAS-LOGO-1-1.png");
        let bp_png = embedded_bagong_pilipinas_png().expect("decode base64 bagong pilipinas logo");
        assert!(bp_png.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(bp_png, disk_bp);

        // Verify undertime math against 08:00-12:00 / 13:00-17:00 on a weekday.
        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let sample_path = fixtures_dir().join("phase2").join("sample_attlog.dat");
        let ds = parse_attlog_file(&sample_path, &backup.users).expect("parse sample");
        let rep = analyze_dtr(&ds, None, None, "", false);

        let tuesday = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        assert_eq!(compute_dpwh_undertime_minutes(tuesday, &rep.daily_rows[0]), 0);

        let temp = make_temp_dir("dpwh_dtr");
        let out_xls = temp.join("blank_dtr.xls");
        let written_xls = export_dpwh_template_xls(&out_xls).expect("export blank dtr.xls");
        assert_eq!(written_xls, disk_xls.len());
        assert_eq!(fs::read(&out_xls).unwrap(), disk_xls);

        let out_dpwh = temp.join("dpwh_dtr.xlsx");
        let sheets = export_dpwh_dtr_xlsx(&rep.daily_rows, &out_dpwh).expect("export dpwh xlsx");
        assert_eq!(sheets, 5);
        let xlsx_bytes = fs::read(&out_dpwh).expect("read dpwh xlsx");
        assert!(xlsx_bytes.starts_with(b"PK\x03\x04"));
        let text = String::from_utf8_lossy(&xlsx_bytes);
        assert!(text.contains("DEPARTMENT OF PUBLIC WORKS AND HIGHWAYS"));
        assert!(text.contains("DAILY TIME RECORD"));
        assert!(text.contains("TOTAL UNDERTIME"));
        assert!(text.contains("xl/media/image1.png"));
        assert!(text.contains("xl/media/image2.png"));
        assert!(text.contains("xl/worksheets/sheet5.xml"));

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn super_admin_requires_numeric_passcode_in_validation_and_csv() {
        use crate::user_dat::PRIVILEGE_SUPER_ADMIN;
        use crate::user_template::UserDatTemplate;

        let mut session = AppSession::new();
        session.create_new_database(None).expect("create blank db");

        // Blank password on Super Admin must fail add_user and validate_backup.
        let blank_admin = UserDatTemplate::new_record(1, "1", "Administrator", PRIVILEGE_SUPER_ADMIN);
        let err = session.add_user(blank_admin).unwrap_err();
        assert!(err.contains("passcode"));

        // Non-numeric password on Super Admin must also fail.
        let mut alpha_admin =
            UserDatTemplate::new_record(1, "1", "Administrator", PRIVILEGE_SUPER_ADMIN);
        alpha_admin.password = "admin1".to_string();
        assert!(session.add_user(alpha_admin).is_err());

        // Numeric password succeeds cleanly.
        let mut valid_admin =
            UserDatTemplate::new_record(1, "1", "Administrator", PRIVILEGE_SUPER_ADMIN);
        valid_admin.password = "12345678".to_string();
        session.add_user(valid_admin).expect("valid super admin");

        // CSV import of Super Admin without passcode must be rejected as an error row.
        let temp = make_temp_dir("csv_admin_pw");
        let csv_path = temp.join("admin_no_pw.csv");
        fs::write(&csv_path, "employee_id,name,role,password\n2,No Pass Admin,Super Admin,\n")
            .unwrap();
        let preview = session.preview_csv(&csv_path).expect("preview csv");
        assert_eq!(preview.error_count, 1);
        assert!(session.commit_last_csv().is_err());

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn configurable_dtr_rules_handle_half_day_and_weekend_ot_flags() {
        use crate::attlog::{analyze_dtr_with_rules, parse_attlog_file, DtrRules};

        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let temp = make_temp_dir("dtr_rules");
        let path = temp.join("rules_attlog.dat");
        // 2026-12-01 (Tue): ID 1 half-day AM (08:00-12:00), ID 9999 half-day PM (13:00-17:00)
        // 2026-12-05 (Sat): ID 1 regular-key weekend punches (state 0/1, 08:00-12:00 + 13:00-17:00)
        let payload = "\
1\t2026-12-01 08:00:00\t1\t0\t1\t0\n\
1\t2026-12-01 12:00:00\t1\t1\t1\t0\n\
9999\t2026-12-01 13:00:00\t1\t0\t1\t0\n\
9999\t2026-12-01 17:00:00\t1\t1\t1\t0\n\
1\t2026-12-05 08:00:00\t1\t0\t1\t0\n\
1\t2026-12-05 12:00:00\t1\t1\t1\t0\n\
1\t2026-12-05 13:00:00\t1\t0\t1\t0\n\
1\t2026-12-05 17:00:00\t1\t1\t1\t0\n";
        fs::write(&path, payload).unwrap();
        let ds = parse_attlog_file(&path, &backup.users).expect("parse");

        // With all auto rules ON (default):
        let rep_on = analyze_dtr_with_rules(&ds, None, None, "", false, DtrRules::default());
        let am_row = &rep_on.daily_rows[0];
        assert_eq!(am_row.am_in, "08:00:00");
        assert_eq!(am_row.am_out, "12:00:00");
        assert!(am_row.pm_in.is_empty() && am_row.pm_out.is_empty());
        assert_eq!(am_row.status, "Half-day (AM)");

        let pm_row = &rep_on.daily_rows[1];
        assert!(pm_row.am_in.is_empty() && pm_row.am_out.is_empty());
        assert_eq!(pm_row.pm_in, "13:00:00");
        assert_eq!(pm_row.pm_out, "17:00:00");
        assert_eq!(pm_row.status, "Half-day (PM)");

        let sat_row = &rep_on.daily_rows[2];
        assert!(sat_row.am_in.is_empty() && sat_row.pm_out.is_empty());
        assert_eq!(sat_row.ot_am_in, "08:00:00");
        assert_eq!(sat_row.ot_am_out, "12:00:00");
        assert_eq!(sat_row.ot_pm_in, "13:00:00");
        assert_eq!(sat_row.ot_pm_out, "17:00:00");
        assert_eq!(sat_row.status, "Weekend OT");

        // With auto_half_day = false and weekend_as_ot = false:
        let off = DtrRules {
            auto_half_day: false,
            weekend_as_ot: false,
            auto_extra_punch_ot: false,
        };
        let rep_off = analyze_dtr_with_rules(&ds, None, None, "", false, off);
        assert_eq!(rep_off.daily_rows[0].am_in, "08:00:00");
        assert_eq!(rep_off.daily_rows[0].pm_out, "12:00:00");
        assert_eq!(rep_off.daily_rows[1].am_in, "13:00:00");
        assert_eq!(rep_off.daily_rows[1].pm_out, "17:00:00");
        assert_eq!(rep_off.daily_rows[2].am_in, "08:00:00");
        assert!(rep_off.daily_rows[2].ot_am_in.is_empty());

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn month_discovery_orders_newest_first_with_upcoming_and_bulk_folder_export_names() {
        use crate::attlog::{analyze_dtr, available_dtr_months, parse_attlog_file};
        use crate::dpwh_dtr::{export_dpwh_dtr_folder, format_dpwh_dtr_filename};

        assert_eq!(
            format_dpwh_dtr_filename("104", "Juan Dela Cruz", 2026, 12),
            "104-Juan Dela Cruz-2026-12-DPWH-DTR.xlsx"
        );
        assert_eq!(
            format_dpwh_dtr_filename("7", "Ana/Reyes:Jr*", 2026, 2),
            "7-Ana Reyes Jr-2026-02-DPWH-DTR.xlsx"
        );
        assert_eq!(
            format_dpwh_dtr_filename("8888", "Unknown employee", 2026, 10),
            "8888-Unknown-2026-10-DPWH-DTR.xlsx"
        );

        let backup = load_usb_folder(&fixtures_dir()).expect("load fixtures");
        let temp = make_temp_dir("month_bulk_export");
        let att_path = temp.join("multi_month_attlog.dat");
        // Mix of Oct, Nov, Dec 2026 punches plus Feb 2024 leap-year check via another dataset.
        let payload = "\
1\t2026-10-15 08:00:00\t1\t0\t1\t0\n\
1\t2026-10-15 17:00:00\t1\t1\t1\t0\n\
9999\t2026-11-04 08:05:00\t1\t0\t1\t0\n\
9999\t2026-11-04 17:00:00\t1\t1\t1\t0\n\
1\t2026-12-01 07:55:00\t1\t0\t1\t0\n\
1\t2026-12-01 12:00:00\t1\t1\t1\t0\n\
1\t2026-12-01 13:00:00\t1\t0\t1\t0\n\
1\t2026-12-01 17:00:00\t1\t1\t1\t0\n\
9999\t2026-12-02 08:00:00\t1\t0\t1\t0\n\
9999\t2026-12-02 17:00:00\t1\t1\t1\t0\n";
        fs::write(&att_path, payload).unwrap();

        let ds = parse_attlog_file(&att_path, &backup.users).expect("parse multi-month");
        let months = available_dtr_months(&ds);
        assert_eq!(months.len(), 4);
        assert!(months[0].is_upcoming);
        assert_eq!(months[0].clean_label, "January 2027");
        assert_eq!(months[0].label, "January 2027 (No records yet)");
        assert_eq!(months[0].start_date, "2027-01-01");
        assert_eq!(months[0].end_date, "2027-01-31");

        assert!(!months[1].is_upcoming);
        assert_eq!(months[1].label, "December 2026");
        assert_eq!(months[2].label, "November 2026");
        assert_eq!(months[3].label, "October 2026");

        let report = analyze_dtr(&ds, None, None, "", false);
        let export_dir = temp.join("dpwh_out");
        let bulk = export_dpwh_dtr_folder(&report.daily_rows, &export_dir).expect("bulk folder");
        assert_eq!(bulk.file_count, 4);
        assert_eq!(bulk.employee_count, 2);
        assert_eq!(bulk.month_count, 3);

        for expected in [
            "1-Sample User-2026-12-DPWH-DTR.xlsx",
            "9999-Unknown-2026-12-DPWH-DTR.xlsx",
            "9999-Unknown-2026-11-DPWH-DTR.xlsx",
            "1-Sample User-2026-10-DPWH-DTR.xlsx",
        ] {
            let p = export_dir.join(expected);
            assert!(p.is_file(), "Missing expected bulk file: {}", p.display());
            let bytes = fs::read(&p).unwrap();
            assert!(bytes.starts_with(b"PK\x03\x04"));
            let text = String::from_utf8_lossy(&bytes);
            assert!(text.contains("xl/worksheets/sheet1.xml"));
            assert!(!text.contains("xl/worksheets/sheet2.xml"));
        }

        // Verify leap-year February end date (2024-02 -> 2024-02-29).
        let leap_path = temp.join("leap_attlog.dat");
        fs::write(&leap_path, "1\t2024-01-10 08:00:00\t1\t0\t1\t0\n").unwrap();
        let ds_leap = parse_attlog_file(&leap_path, &backup.users).expect("parse leap");
        let leap_months = available_dtr_months(&ds_leap);
        assert_eq!(leap_months[0].clean_label, "February 2024");
        assert_eq!(leap_months[0].end_date, "2024-02-29");

        let _ = fs::remove_dir_all(&temp);
    }

    #[test]
    fn full_legal_name_persists_locally_and_flows_to_dpwh_xlsx_and_csv() {
        use crate::attlog::{analyze_dtr, parse_attlog_file_with_legal_names};
        use crate::csv_io::{export_roster_csv, import_roster_csv};
        use crate::dpwh_dtr::export_dpwh_dtr_folder;
        use crate::user_dat::PRIVILEGE_EMPLOYEE;
        use crate::user_template::UserDatTemplate;
        use bk100_env::paths::local_legal_names_path_in;

        let temp = make_temp_dir("full_legal_name");
        let usb_a = temp.join("usb_a");
        let usb_b = temp.join("usb_b");
        let local_dir = temp.join("app_data");
        fs::create_dir_all(&usb_a).expect("create usb_a");
        fs::create_dir_all(&usb_b).expect("create usb_b");

        let mut session = AppSession::with_local_legal_names_dir(Some(local_dir.clone()));
        session.create_new_database(Some(&usb_a)).expect("create db");

        let rec1 = UserDatTemplate::new_record(1, "101", "Penaflorida, M. C.", PRIVILEGE_EMPLOYEE);
        let legal1 = "Ma. Concepcion Peñaflorida-Dela Cruz";
        session
            .add_user_with_legal_name(rec1, legal1)
            .expect("add user with long legal name");

        // Adding a staff member whose legal name matches Device Name leaves legal_names empty for ID 102.
        let rec2 = UserDatTemplate::new_record(2, "102", "Juan Cruz", PRIVILEGE_EMPLOYEE);
        session
            .add_user_with_legal_name(rec2, "Juan Cruz")
            .expect("add user with same legal name");
        assert_eq!(
            session.backup.as_ref().unwrap().full_legal_name("101"),
            legal1
        );
        assert_eq!(session.backup.as_ref().unwrap().full_legal_name("102"), "");

        // Undo removes rec2 before saving.
        assert!(session.undo());
        assert_eq!(session.backup.as_ref().unwrap().users.len(), 1);
        session.save_to_usb(Some(&usb_a)).expect("save to usb_a");

        // USB root holds user.dat and legal_names.csv only (no .bak or .tmp), and local PC holds UUID-prefixed copy.
        let mut usb_entries: Vec<String> = fs::read_dir(&usb_a)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        usb_entries.sort();
        assert_eq!(
            usb_entries,
            vec!["legal_names.csv".to_string(), "user.dat".to_string()]
        );
        let usb_legal_a = usb_a.join("legal_names.csv");
        let local_legal_a = local_legal_names_path_in(&local_dir, &usb_a);
        assert!(local_legal_a.is_file());
        assert_eq!(
            fs::read_to_string(&usb_legal_a).unwrap(),
            fs::read_to_string(&local_legal_a).unwrap()
        );

        // Save a second USB folder with overlapping Employee ID 101 and confirm distinct local UUID files.
        let mut session_b = AppSession::with_local_legal_names_dir(Some(local_dir.clone()));
        session_b.create_new_database(Some(&usb_b)).expect("create db b");
        let legal_b = "Roberto Niñonuevo";
        session_b
            .add_user_with_legal_name(
                UserDatTemplate::new_record(1, "101", "Ninonuevo, R.", PRIVILEGE_EMPLOYEE),
                legal_b,
            )
            .expect("add user b");
        session_b.save_to_usb(Some(&usb_b)).expect("save to usb_b");
        let local_legal_b = local_legal_names_path_in(&local_dir, &usb_b);
        assert_ne!(local_legal_a, local_legal_b);
        assert!(local_legal_b.is_file());

        // Dual-side check 1: deleting USB legal_names.csv recovers from local UUID copy with a warning.
        fs::remove_file(&usb_legal_a).expect("remove usb_a legal_names.csv");
        let mut recovered = AppSession::with_local_legal_names_dir(Some(local_dir.clone()));
        recovered.load_folder(&usb_a).expect("reload usb_a missing usb csv");
        let b_rec = recovered.backup.as_ref().unwrap();
        assert_eq!(b_rec.full_legal_name("101"), legal1);
        assert!(b_rec
            .warnings
            .iter()
            .any(|w| w.contains("missing legal_names.csv")));

        // Dual-side check 2: mismatched USB legal_names.csv loads USB copy, warns, and save_to_usb re-syncs.
        fs::write(&usb_legal_a, "employee_id,full_legal_name\n101,USB Updated Name\n")
            .expect("write different usb csv");
        recovered.load_folder(&usb_a).expect("reload usb_a mismatch");
        let b_mis = recovered.backup.as_ref().unwrap();
        assert_eq!(b_mis.full_legal_name("101"), "USB Updated Name");
        assert!(b_mis
            .warnings
            .iter()
            .any(|w| w.contains("differs from the local PC copy")));
        recovered.save_to_usb(Some(&usb_a)).expect("re-sync both");
        assert_eq!(
            fs::read_to_string(&usb_legal_a).unwrap(),
            fs::read_to_string(&local_legal_a).unwrap()
        );

        // Restore legal1 cleanly for DPWH export and CSV round-trip checks, keeping usb_b isolated.
        let mut rec_restore =
            UserDatTemplate::new_record(1, "101", "Penaflorida, M. C.", PRIVILEGE_EMPLOYEE);
        rec_restore.uid = 1;
        recovered
            .edit_user_with_legal_name(1, rec_restore, legal1)
            .expect("restore legal1");
        recovered.save_to_usb(Some(&usb_a)).expect("save restored legal1");

        // Reload USB folder + attlog into a fresh session and check usb_b stayed isolated.
        let att_path = usb_a.join("1_attlog.dat");
        fs::write(
            &att_path,
            "101\t2026-12-03 08:00:00\t1\t0\t1\t0\n\
             101\t2026-12-03 12:00:00\t1\t1\t1\t0\n\
             101\t2026-12-03 13:00:00\t1\t0\t1\t0\n\
             101\t2026-12-03 17:00:00\t1\t1\t1\t0\n",
        )
        .unwrap();

        let mut reloaded_b = AppSession::with_local_legal_names_dir(Some(local_dir.clone()));
        reloaded_b.load_folder(&usb_b).expect("reload usb_b");
        assert_eq!(reloaded_b.backup.as_ref().unwrap().full_legal_name("101"), legal_b);

        let mut reloaded = AppSession::with_local_legal_names_dir(Some(local_dir.clone()));
        reloaded.load_folder(&usb_a).expect("reload usb_a");
        let b2 = reloaded.backup.as_ref().unwrap();
        assert_eq!(b2.full_legal_name("101"), legal1);
        assert_eq!(b2.effective_legal_name(&b2.users[0]), legal1);

        let ds = parse_attlog_file_with_legal_names(&att_path, &b2.users, &b2.legal_names)
            .expect("parse attlog with legal names");
        let report = analyze_dtr(&ds, None, None, "", false);
        assert_eq!(report.daily_rows[0].employee_name, legal1);

        let dpwh_dir = temp.join("dpwh_export");
        let bulk = export_dpwh_dtr_folder(&report.daily_rows, &dpwh_dir).expect("bulk export");
        assert_eq!(bulk.file_count, 1);
        let expected_xlsx =
            dpwh_dir.join("101-Ma. Concepcion Peñaflorida-Dela Cruz-2026-12-DPWH-DTR.xlsx");
        assert!(expected_xlsx.is_file());
        let xlsx_text = String::from_utf8_lossy(&fs::read(&expected_xlsx).unwrap()).into_owned();
        assert!(xlsx_text.contains("December 01, 2026 - December 31, 2026"));
        assert!(xlsx_text.contains("MA. CONCEPCION PEÑAFLORIDA-DELA CRUZ"));
        assert!(!xlsx_text.contains("Employee: "));
        assert!(!xlsx_text.contains("H10:I10"));
        assert!(xlsx_text.contains("<mergeCell ref=\"A56:C56\"/>"));
        assert!(xlsx_text.contains("<mergeCell ref=\"E56:F56\"/>"));
        assert!(xlsx_text.contains("<mergeCell ref=\"H56:I56\"/>"));
        assert!(xlsx_text.contains("<c r=\"H56\" s=\"8\"/>"));
        assert!(xlsx_text.contains("<c r=\"I56\" s=\"8\"/>"));

        // Export CSV -> reload into blank session -> verifies round-trip of full_legal_name.
        let roster_csv = temp.join("roster_with_legal.csv");
        export_roster_csv(b2, &roster_csv).expect("export roster csv");
        let csv_body = fs::read_to_string(&roster_csv).unwrap();
        assert!(csv_body.contains("employee_id,name,full_legal_name"));
        assert!(csv_body.contains(legal1));

        let mut blank = AppSession::new();
        blank.create_new_database(None).unwrap();
        let preview =
            import_roster_csv(&roster_csv, blank.backup.as_ref().unwrap()).expect("preview");
        assert_eq!(preview.error_count, 0);
        assert_eq!(
            preview.merged_legal_names.get("101").map(String::as_str),
            Some(legal1)
        );

        let _ = fs::remove_dir_all(&temp);
    }
}
