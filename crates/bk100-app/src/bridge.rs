//! Typed cxx FFI bridge between pure Rust domain state and thin C++ Qt 6 QML bridge.

pub use crate::{
    rust_add_employee, rust_clear_attlog, rust_clear_session, rust_commit_csv,
    rust_create_new_user_dat, rust_detect_usb_drives, rust_edit_employee, rust_export_csv,
    rust_export_csv_template, rust_export_diagnostic_report, rust_export_dpwh_dtr_folder,
    rust_export_dpwh_template_xls, rust_export_dtr_daily_csv, rust_export_dtr_daily_xlsx,
    rust_export_dtr_raw_csv, rust_export_dtr_raw_xlsx, rust_export_roster_xlsx,
    rust_get_config_snapshot, rust_get_dtr_snapshot, rust_get_snapshot, rust_load_attlog,
    rust_load_folder, rust_local_backup_dir, rust_preview_csv, rust_remove_employee,
    rust_remove_employees, rust_save_to_usb, rust_undo, rust_validate_draft,
};

#[cxx::bridge(namespace = "bk100")]
pub mod ffi {
    #[derive(Debug, Clone)]
    struct DriveInfo {
        path: String,
        label: String,
        fs_type: String,
        is_fat32: bool,
        has_user_dat: bool,
    }

    #[derive(Debug, Clone)]
    struct FindingItem {
        severity: String,
        code: String,
        message: String,
        uid: u16,
        row_index: i32,
    }

    #[derive(Debug, Clone)]
    struct EmployeeRow {
        uid: u16,
        user_id: String,
        name: String,
        full_legal_name: String,
        privilege: u8,
        role_label: String,
        password: String,
        card: u32,
        group: u8,
        biometrics: String,
        biometrics_tech: String,
        has_biometrics: bool,
        status: String,
        has_error: bool,
        has_warning: bool,
        hex_dump: String,
    }

    #[derive(Debug, Clone)]
    struct PreflightItem {
        severity: String,
        code: String,
        message: String,
    }

    #[derive(Debug, Clone)]
    struct FileInventoryItem {
        name: String,
        size_bytes: u64,
    }

    #[derive(Debug, Clone)]
    struct SessionSnapshot {
        view_state: String,
        is_new_database: bool,
        folder_path: String,
        folder_display: String,
        summary_text: String,
        error_message: String,
        is_dirty: bool,
        can_undo: bool,
        can_save: bool,
        error_count: usize,
        warning_count: usize,
        device_serial: String,
        backup_timestamp: String,
        fp10_1_status: String,
        next_safe_uid: u16,
        suggested_user_id: String,
        employees: Vec<EmployeeRow>,
        findings: Vec<FindingItem>,
        preflight: Vec<PreflightItem>,
        files: Vec<FileInventoryItem>,
    }

    #[derive(Debug, Clone)]
    struct DraftValidationResult {
        has_errors: bool,
        has_warnings: bool,
        summary: String,
    }

    #[derive(Debug, Clone)]
    struct CsvPreviewRowItem {
        row_number: usize,
        action: String,
        uid: u16,
        user_id: String,
        name: String,
        role_label: String,
        message: String,
    }

    #[derive(Debug, Clone)]
    struct CsvPreviewResult {
        ok: bool,
        error_message: String,
        added_count: usize,
        updated_count: usize,
        error_count: usize,
        used_latin1_fallback: bool,
        has_blocking_conflicts: bool,
        conflict_summary: String,
        rows: Vec<CsvPreviewRowItem>,
    }

    #[derive(Debug, Clone)]
    struct ActionResult {
        ok: bool,
        message: String,
        backup_path: String,
        saved_path: String,
    }

    #[derive(Debug, Clone)]
    struct DtrDailyRowItem {
        date: String,
        employee_id: String,
        employee_name: String,
        am_in: String,
        am_out: String,
        pm_in: String,
        pm_out: String,
        ot_am_in: String,
        ot_am_out: String,
        ot_pm_in: String,
        ot_pm_out: String,
        total_hours: String,
        punch_count: usize,
        status: String,
        has_issue: bool,
    }

    #[derive(Debug, Clone)]
    struct DtrIssueItem {
        severity: String,
        code: String,
        date: String,
        employee_id: String,
        message: String,
    }

    #[derive(Debug, Clone)]
    struct DtrMonthOptionItem {
        ym_key: String,
        label: String,
        clean_label: String,
        start_date: String,
        end_date: String,
        is_upcoming: bool,
    }

    #[derive(Debug, Clone)]
    struct DtrSnapshot {
        view_state: String,
        source_path: String,
        summary_text: String,
        error_message: String,
        min_date: String,
        max_date: String,
        total_punches: usize,
        filtered_punches_count: usize,
        issue_count: usize,
        available_months: Vec<DtrMonthOptionItem>,
        daily_rows: Vec<DtrDailyRowItem>,
        issues: Vec<DtrIssueItem>,
    }

    #[derive(Debug, Clone)]
    struct ConfigCheckView {
        severity: String,
        category: String,
        code: String,
        title: String,
        detail: String,
    }

    #[derive(Debug, Clone)]
    struct ConfigSnapshot {
        view_state: String,
        summary_text: String,
        device_serial: String,
        backup_format: String,
        backup_timestamp: String,
        backup_status: String,
        capacity_lines: Vec<String>,
        role_lines: Vec<String>,
        pass_count: usize,
        warning_count: usize,
        error_count: usize,
        checks: Vec<ConfigCheckView>,
    }

    extern "Rust" {
        fn rust_detect_usb_drives() -> Vec<DriveInfo>;
        fn rust_get_snapshot() -> SessionSnapshot;
        fn rust_load_folder(folder: &str) -> ActionResult;
        fn rust_create_new_user_dat(folder: &str) -> ActionResult;
        fn rust_clear_session() -> SessionSnapshot;
        fn rust_validate_draft(
            is_edit: bool,
            existing_uid: u16,
            uid: u16,
            user_id: &str,
            name: &str,
            privilege: u8,
            password: &str,
            card_str: &str,
            group: u8,
        ) -> DraftValidationResult;
        fn rust_add_employee(
            uid: u16,
            user_id: &str,
            name: &str,
            full_legal_name: &str,
            privilege: u8,
            password: &str,
            card_str: &str,
            group: u8,
        ) -> ActionResult;
        fn rust_edit_employee(
            original_uid: u16,
            user_id: &str,
            name: &str,
            full_legal_name: &str,
            privilege: u8,
            password: &str,
            card_str: &str,
            group: u8,
        ) -> ActionResult;
        fn rust_remove_employee(uid: u16) -> ActionResult;
        fn rust_remove_employees(uids: &[u16]) -> ActionResult;
        fn rust_undo() -> ActionResult;
        fn rust_preview_csv(csv_path: &str) -> CsvPreviewResult;
        fn rust_commit_csv() -> ActionResult;
        fn rust_export_csv(target_path: &str) -> ActionResult;
        fn rust_export_csv_template(target_path: &str) -> ActionResult;
        fn rust_export_roster_xlsx(target_path: &str) -> ActionResult;
        fn rust_local_backup_dir() -> String;
        fn rust_save_to_usb(target_dir: &str) -> ActionResult;
        fn rust_load_attlog(path: &str) -> ActionResult;
        fn rust_clear_attlog();
        fn rust_get_dtr_snapshot(
            from_date: &str,
            to_date: &str,
            query: &str,
            issues_only: bool,
            auto_half_day: bool,
            weekend_as_ot: bool,
            auto_extra_punch_ot: bool,
        ) -> DtrSnapshot;
        fn rust_export_dtr_daily_csv(
            from_date: &str,
            to_date: &str,
            query: &str,
            issues_only: bool,
            auto_half_day: bool,
            weekend_as_ot: bool,
            auto_extra_punch_ot: bool,
            target_path: &str,
        ) -> ActionResult;
        fn rust_export_dtr_daily_xlsx(
            from_date: &str,
            to_date: &str,
            query: &str,
            issues_only: bool,
            auto_half_day: bool,
            weekend_as_ot: bool,
            auto_extra_punch_ot: bool,
            target_path: &str,
        ) -> ActionResult;
        fn rust_export_dtr_raw_csv(
            from_date: &str,
            to_date: &str,
            query: &str,
            target_path: &str,
        ) -> ActionResult;
        fn rust_export_dtr_raw_xlsx(
            from_date: &str,
            to_date: &str,
            query: &str,
            target_path: &str,
        ) -> ActionResult;
        fn rust_export_dpwh_dtr_folder(
            from_date: &str,
            to_date: &str,
            query: &str,
            issues_only: bool,
            auto_half_day: bool,
            weekend_as_ot: bool,
            auto_extra_punch_ot: bool,
            target_dir: &str,
        ) -> ActionResult;
        fn rust_export_dpwh_template_xls(target_path: &str) -> ActionResult;
        fn rust_get_config_snapshot() -> ConfigSnapshot;
        fn rust_export_diagnostic_report(target_path: &str) -> ActionResult;
    }

    unsafe extern "C++" {
        include!("qt_bridge.h");

        fn run_qt_app(initial_folder: &str) -> i32;
        fn verify_qt_ui(initial_folder: &str, out_dir: &str) -> i32;
    }
}
