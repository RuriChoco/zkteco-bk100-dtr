//! Pure Rust domain logic and USB hardware codecs for ZKTeco BK100 Pro.

pub mod attlog;
pub mod backup_meta;
pub mod biometrics;
pub mod config;
pub mod csv_io;
pub mod session;
pub mod user_dat;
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
            b"employee_id,name,role,password\r\n1,D Updated,Admin,5678\r\n1002,Ana Reyes,Employee,\r\n",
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
        assert_eq!(users[2].privilege, 6);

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
            .contains("date,employee_id,employee_name,am_in,am_out,pm_in,pm_out,ot_in,ot_out,total_hours"));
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
        assert_eq!(report.roles.admins + report.roles.super_admins, 0);
        assert!(report.checks.iter().any(|c| c.code == "BACKUP_ARCHIVE_OK"));
        assert!(report.checks.iter().any(|c| c.code == "NO_ADMIN_ACCOUNT"));
        assert!(report.checks.iter().any(|c| c.code == "UNNAMED_EMPLOYEES"));
        assert!(report.checks.iter().any(|c| c.code == "GROUPS_AND_TZ_STANDARD"));

        // Add Super Admin with non-default group & custom timezones -> policy flags flip cleanly.
        let mut modified = backup.clone();
        modified.users.push(UserRecord {
            uid: 4,
            privilege: 14,
            password: String::new(),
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
        assert!(body.contains("NO_ADMIN_ACCOUNT") || body.contains("No Admin"));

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
        // ID 1 uses explicit OT-In (state 4) and OT-Out (state 5).
        // ID 9999 has 6 regular punches (AM, PM, plus evening OT without OT key).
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
9999\t2026-12-03 20:00:00\t1\t1\t1\t0\n";
        fs::write(&ot_path, payload).unwrap();

        let ds = parse_attlog_file(&ot_path, &backup.users).expect("parse ot attlog");
        let report = analyze_dtr(&ds, None, None, "", false);
        assert_eq!(report.daily_rows.len(), 2);

        let r1 = &report.daily_rows[0];
        assert_eq!(r1.ot_in, "17:30:00");
        assert_eq!(r1.ot_out, "19:30:00");
        assert_eq!(r1.total_hours, "10.00");
        assert!(!r1.has_issue);

        let r2 = &report.daily_rows[1];
        assert_eq!(r2.ot_in, "18:00:00");
        assert_eq!(r2.ot_out, "20:00:00");
        assert_eq!(r2.total_hours, "10.00");
        assert!(!r2.has_issue);

        let tmpl = temp.join("template.csv");
        export_roster_csv_template(&tmpl).expect("template csv");
        assert_eq!(
            fs::read_to_string(&tmpl).unwrap().trim(),
            "employee_id,name,role,password,card,group"
        );

        let roster_xlsx = temp.join("roster.xlsx");
        let daily_xlsx = temp.join("daily.xlsx");
        let raw_xlsx = temp.join("raw.xlsx");
        assert_eq!(export_roster_xlsx(&backup, &roster_xlsx).expect("roster xlsx"), 3);
        assert_eq!(
            export_dtr_daily_xlsx(&report.daily_rows, &daily_xlsx).expect("daily xlsx"),
            2
        );
        assert_eq!(
            export_dtr_raw_xlsx(&report.filtered_punches, &raw_xlsx).expect("raw xlsx"),
            12
        );

        for p in [&roster_xlsx, &daily_xlsx, &raw_xlsx] {
            let bytes = fs::read(p).expect("read xlsx");
            assert!(bytes.starts_with(b"PK\x03\x04"));
            let text = String::from_utf8_lossy(&bytes);
            assert!(text.contains("xl/worksheets/sheet1.xml"));
            assert!(text.contains("xl/workbook.xml"));
        }

        let _ = fs::remove_dir_all(&temp);
    }
}
