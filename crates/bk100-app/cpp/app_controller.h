#pragma once

#include "models.h"

#include <QObject>
#include <QPalette>
#include <QSettings>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <QVariantMap>

namespace bk100 {

class AppController : public QObject {
    Q_OBJECT

    // View models exposed to QML
    Q_PROPERTY(QObject* employeeModel READ employeeModel CONSTANT)
    Q_PROPERTY(QObject* findingModel READ findingModel CONSTANT)
    Q_PROPERTY(QObject* fileInventoryModel READ fileInventoryModel CONSTANT)
    Q_PROPERTY(QObject* preflightModel READ preflightModel CONSTANT)
    Q_PROPERTY(QObject* dtrModel READ dtrModel CONSTANT)
    Q_PROPERTY(QObject* dtrIssueModel READ dtrIssueModel CONSTANT)
    Q_PROPERTY(QObject* configCheckModel READ configCheckModel CONSTANT)
    Q_PROPERTY(QObject* csvPreviewModel READ csvPreviewModel CONSTANT)
    Q_PROPERTY(QObject* driveListModel READ driveListModel CONSTANT)

    // Session & Employee state
    Q_PROPERTY(QString viewState READ viewState NOTIFY sessionChanged)
    Q_PROPERTY(bool isNewDatabase READ isNewDatabase NOTIFY sessionChanged)
    Q_PROPERTY(QString folderPath READ folderPath NOTIFY sessionChanged)
    Q_PROPERTY(QString folderDisplay READ folderDisplay NOTIFY sessionChanged)
    Q_PROPERTY(QString summaryText READ summaryText NOTIFY sessionChanged)
    Q_PROPERTY(QString errorMessage READ errorMessage NOTIFY sessionChanged)
    Q_PROPERTY(bool isDirty READ isDirty NOTIFY sessionChanged)
    Q_PROPERTY(bool canUndo READ canUndo NOTIFY sessionChanged)
    Q_PROPERTY(bool canSave READ canSave NOTIFY sessionChanged)
    Q_PROPERTY(int errorCount READ errorCount NOTIFY sessionChanged)
    Q_PROPERTY(int warningCount READ warningCount NOTIFY sessionChanged)
    Q_PROPERTY(int employeeCount READ employeeCount NOTIFY sessionChanged)
    Q_PROPERTY(int nextSafeUid READ nextSafeUid NOTIFY sessionChanged)
    Q_PROPERTY(QString suggestedUserId READ suggestedUserId NOTIFY sessionChanged)
    Q_PROPERTY(QString deviceSerial READ deviceSerial NOTIFY sessionChanged)
    Q_PROPERTY(QString backupTimestamp READ backupTimestamp NOTIFY sessionChanged)
    Q_PROPERTY(QString fp101Status READ fp101Status NOTIFY sessionChanged)
    Q_PROPERTY(QString statusNotice READ statusNotice NOTIFY statusNoticeChanged)
    Q_PROPERTY(QString statusNoticeSeverity READ statusNoticeSeverity NOTIFY statusNoticeChanged)

    // Schedule Time Data (DTR) state
    Q_PROPERTY(QString dtrViewState READ dtrViewState NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrSourcePath READ dtrSourcePath NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrSummaryText READ dtrSummaryText NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrErrorMessage READ dtrErrorMessage NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrMinDate READ dtrMinDate NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrMaxDate READ dtrMaxDate NOTIFY dtrChanged)
    Q_PROPERTY(int dtrTotalPunches READ dtrTotalPunches NOTIFY dtrChanged)
    Q_PROPERTY(int dtrIssueCount READ dtrIssueCount NOTIFY dtrChanged)
    Q_PROPERTY(QStringList dtrEmployeeIndexOptions READ dtrEmployeeIndexOptions NOTIFY dtrChanged)
    Q_PROPERTY(QStringList dtrMonthOptions READ dtrMonthOptions NOTIFY dtrChanged)
    Q_PROPERTY(int dtrSelectedMonthIndex READ dtrSelectedMonthIndex NOTIFY dtrChanged)
    Q_PROPERTY(bool dtrSelectedMonthIsUpcoming READ dtrSelectedMonthIsUpcoming NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrSelectedMonthLabel READ dtrSelectedMonthLabel NOTIFY dtrChanged)
    Q_PROPERTY(QString dtrLatestMonthLabel READ dtrLatestMonthLabel NOTIFY dtrChanged)

    // Device Settings / Health state
    Q_PROPERTY(QString configViewState READ configViewState NOTIFY configChanged)
    Q_PROPERTY(QString configSummaryText READ configSummaryText NOTIFY configChanged)
    Q_PROPERTY(QString configDeviceSerial READ configDeviceSerial NOTIFY configChanged)
    Q_PROPERTY(QString configBackupStatus READ configBackupStatus NOTIFY configChanged)
    Q_PROPERTY(QStringList configCapacityLines READ configCapacityLines NOTIFY configChanged)
    Q_PROPERTY(QStringList configRoleLines READ configRoleLines NOTIFY configChanged)
    Q_PROPERTY(QString localBackupDir READ localBackupDir CONSTANT)
    Q_PROPERTY(QString monoFontFamily READ monoFontFamily CONSTANT)
    Q_PROPERTY(QString usbIconName READ usbIconName CONSTANT)

    // Persisted application settings
    Q_PROPERTY(QString themeMode READ themeMode WRITE setThemeMode NOTIFY settingsChanged)
    Q_PROPERTY(bool isDark READ isDark NOTIFY settingsChanged)
    Q_PROPERTY(bool reducedMotion READ reducedMotion WRITE setReducedMotion NOTIFY settingsChanged)
    Q_PROPERTY(QString defaultExportFormat READ defaultExportFormat WRITE setDefaultExportFormat NOTIFY settingsChanged)
    Q_PROPERTY(bool dtrAutoHalfDay READ dtrAutoHalfDay WRITE setDtrAutoHalfDay NOTIFY settingsChanged)
    Q_PROPERTY(bool dtrWeekendAsOt READ dtrWeekendAsOt WRITE setDtrWeekendAsOt NOTIFY settingsChanged)
    Q_PROPERTY(bool dtrAutoExtraPunchOt READ dtrAutoExtraPunchOt WRITE setDtrAutoExtraPunchOt NOTIFY settingsChanged)

public:
    explicit AppController(const QString& initial_folder, QObject* parent = nullptr);

    QObject* employeeModel() { return &employee_model_; }
    QObject* findingModel() { return &finding_model_; }
    QObject* fileInventoryModel() { return &file_inventory_model_; }
    QObject* preflightModel() { return &preflight_model_; }
    QObject* dtrModel() { return &dtr_model_; }
    QObject* dtrIssueModel() { return &dtr_issue_model_; }
    QObject* configCheckModel() { return &config_check_model_; }
    QObject* csvPreviewModel() { return &csv_preview_model_; }
    QObject* driveListModel() { return &drive_list_model_; }

    QString viewState() const { return view_state_; }
    bool isNewDatabase() const { return is_new_database_; }
    QString folderPath() const { return folder_path_; }
    QString folderDisplay() const { return folder_display_; }
    QString summaryText() const { return summary_text_; }
    QString errorMessage() const { return error_message_; }
    bool isDirty() const { return is_dirty_; }
    bool canUndo() const { return can_undo_; }
    bool canSave() const { return can_save_; }
    int errorCount() const { return error_count_; }
    int warningCount() const { return warning_count_; }
    int employeeCount() const { return employee_count_; }
    int nextSafeUid() const { return next_safe_uid_; }
    QString suggestedUserId() const { return suggested_user_id_; }
    QString deviceSerial() const { return device_serial_; }
    QString backupTimestamp() const { return backup_timestamp_; }
    QString fp101Status() const { return fp101_status_; }
    QString statusNotice() const { return status_notice_; }
    QString statusNoticeSeverity() const { return status_notice_severity_; }

    QString dtrViewState() const { return dtr_view_state_; }
    QString dtrSourcePath() const { return dtr_source_path_; }
    QString dtrSummaryText() const { return dtr_summary_text_; }
    QString dtrErrorMessage() const { return dtr_error_message_; }
    QString dtrMinDate() const { return dtr_min_date_; }
    QString dtrMaxDate() const { return dtr_max_date_; }
    int dtrTotalPunches() const { return dtr_total_punches_; }
    int dtrIssueCount() const { return dtr_issue_count_; }
    QStringList dtrEmployeeIndexOptions() const { return dtr_employee_index_options_; }
    QStringList dtrMonthOptions() const { return dtr_month_options_; }
    int dtrSelectedMonthIndex() const { return dtr_selected_month_index_; }
    bool dtrSelectedMonthIsUpcoming() const { return dtr_selected_month_is_upcoming_; }
    QString dtrSelectedMonthLabel() const { return dtr_selected_month_label_; }
    QString dtrLatestMonthLabel() const { return dtr_latest_month_label_; }

    QString configViewState() const { return config_view_state_; }
    QString configSummaryText() const { return config_summary_text_; }
    QString configDeviceSerial() const { return config_device_serial_; }
    QString configBackupStatus() const { return config_backup_status_; }
    QStringList configCapacityLines() const { return config_capacity_lines_; }
    QStringList configRoleLines() const { return config_role_lines_; }
    QString localBackupDir() const { return local_backup_dir_; }
    QString monoFontFamily() const { return mono_font_family_; }
    QString usbIconName() const { return usb_icon_name_; }

    QString themeMode() const { return theme_mode_; }
    void setThemeMode(const QString& mode);
    void reapplyTheme();
    bool isDark() const { return is_dark_; }
    bool reducedMotion() const { return reduced_motion_; }
    void setReducedMotion(bool reduced);
    QString defaultExportFormat() const { return default_export_format_; }
    void setDefaultExportFormat(const QString& fmt);
    bool dtrAutoHalfDay() const { return dtr_auto_half_day_; }
    void setDtrAutoHalfDay(bool enabled);
    bool dtrWeekendAsOt() const { return dtr_weekend_as_ot_; }
    void setDtrWeekendAsOt(bool enabled);
    bool dtrAutoExtraPunchOt() const { return dtr_auto_extra_punch_ot_; }
    void setDtrAutoExtraPunchOt(bool enabled);

    Q_INVOKABLE QString urlToLocalFile(const QUrl& url) const;
    Q_INVOKABLE QString pickFolder(const QString& title, const QString& start_dir = QString());
    Q_INVOKABLE QString pickOpenFile(
        const QString& title,
        const QString& filter,
        const QString& start_dir = QString());
    Q_INVOKABLE QString pickSaveFile(
        const QString& title,
        const QString& default_name,
        const QString& filter);
    Q_INVOKABLE void openLocalBackupFolder();
    Q_INVOKABLE int utf8ByteLength(const QString& text) const;
    Q_INVOKABLE void copyToClipboard(const QString& text) const;
    Q_INVOKABLE void clearStatusNotice();

    Q_INVOKABLE void detectDrives();
    Q_INVOKABLE QVariantMap loadFolder(const QString& folder);
    Q_INVOKABLE QVariantMap createNewUserDat(const QString& folder = QString());
    Q_INVOKABLE QVariantMap reloadFolder();
    Q_INVOKABLE void clearSession();

    Q_INVOKABLE void setEmployeeSearch(const QString& query);
    Q_INVOKABLE void setEmployeeSort(const QString& column, bool ascending);
    Q_INVOKABLE QVariantMap validateDraft(
        bool is_edit,
        int existing_uid,
        int uid,
        const QString& user_id,
        const QString& name,
        int privilege,
        const QString& password,
        const QString& card_str,
        int group) const;
    Q_INVOKABLE QVariantMap addEmployee(
        int uid,
        const QString& user_id,
        const QString& name,
        const QString& full_legal_name,
        int privilege,
        const QString& password,
        const QString& card_str,
        int group);
    Q_INVOKABLE QVariantMap editEmployee(
        int original_uid,
        const QString& user_id,
        const QString& name,
        const QString& full_legal_name,
        int privilege,
        const QString& password,
        const QString& card_str,
        int group);
    Q_INVOKABLE QVariantMap removeEmployee(int uid);
    Q_INVOKABLE QVariantMap removeEmployees(const QVariantList& uids);
    Q_INVOKABLE QVariantMap undo();
    Q_INVOKABLE QVariantMap saveToUsb(const QString& target_dir);

    Q_INVOKABLE QVariantMap previewCsv(const QString& csv_path);
    Q_INVOKABLE QVariantMap commitCsv();
    Q_INVOKABLE QVariantMap exportCsvTemplate(const QString& target_path);

    Q_INVOKABLE QVariantMap loadAttlog(const QString& path);
    Q_INVOKABLE void clearAttlog();
    Q_INVOKABLE void selectDtrMonth(int month_index);
    Q_INVOKABLE void refreshDtr(
        int month_index,
        const QString& query,
        int employee_index,
        bool issues_only);
    Q_INVOKABLE void setDtrSort(const QString& column, bool ascending);

    Q_INVOKABLE QVariantMap exportData(
        const QString& dataset_key,
        const QString& format_key,
        const QString& target_path);
    Q_INVOKABLE QVariantMap exportDpwhTemplateXls(const QString& target_path);
    Q_INVOKABLE QVariantMap exportDiagnosticReport(const QString& target_path);

signals:
    void sessionChanged();
    void statusNoticeChanged();
    void dtrChanged();
    void configChanged();
    void settingsChanged();

private:
    void refreshAllSnapshots(bool rebuild_dtr_index);
    void refreshSessionSnapshot();
    void refreshDtrSnapshot(bool rebuild_index);
    void refreshConfigSnapshot();
    void applyColorScheme();
    void setNotice(const QString& severity, const QString& message);
    static QVariantMap actionToMap(const ActionResult& res);

    void applySelectedMonthIndex(int month_index);
    void resetDtrFilters();

    QSettings settings_;

    EmployeeModel employee_model_;
    FindingModel finding_model_;
    FileInventoryModel file_inventory_model_;
    PreflightModel preflight_model_;
    DtrModel dtr_model_;
    DtrIssueModel dtr_issue_model_;
    ConfigCheckModel config_check_model_;
    CsvPreviewModel csv_preview_model_;
    DriveListModel drive_list_model_;

    QString view_state_ = QStringLiteral("empty");
    bool is_new_database_ = false;
    QString folder_path_;
    QString folder_display_;
    QString summary_text_ = QStringLiteral("No USB drive loaded");
    QString error_message_;
    bool is_dirty_ = false;
    bool can_undo_ = false;
    bool can_save_ = false;
    int error_count_ = 0;
    int warning_count_ = 0;
    int employee_count_ = 0;
    int next_safe_uid_ = 1;
    QString suggested_user_id_ = QStringLiteral("1");
    QString device_serial_;
    QString backup_timestamp_;
    QString fp101_status_;
    QString status_notice_;
    QString status_notice_severity_ = QStringLiteral("ready");

    QString dtr_view_state_ = QStringLiteral("empty");
    QString dtr_source_path_;
    QString dtr_summary_text_ = QStringLiteral("No attendance log loaded");
    QString dtr_error_message_;
    QString dtr_min_date_;
    QString dtr_max_date_;
    int dtr_total_punches_ = 0;
    int dtr_issue_count_ = 0;
    QStringList dtr_employee_index_options_{QStringLiteral("All Employees")};
    QStringList dtr_employee_index_ids_{QString()};
    QStringList dtr_month_options_;
    QStringList dtr_month_clean_labels_;
    QStringList dtr_month_starts_;
    QStringList dtr_month_ends_;
    QList<bool> dtr_month_upcoming_;
    int dtr_selected_month_index_ = 0;
    bool dtr_selected_month_is_upcoming_ = false;
    QString dtr_selected_month_label_;
    QString dtr_latest_month_label_;

    QString dtr_from_date_;
    QString dtr_to_date_;
    QString dtr_query_;
    int dtr_employee_index_ = 0;
    bool dtr_issues_only_ = false;

    QString config_view_state_ = QStringLiteral("empty");
    QString config_summary_text_ = QStringLiteral("No USB drive loaded");
    QString config_device_serial_;
    QString config_backup_status_;
    QStringList config_capacity_lines_;
    QStringList config_role_lines_;
    QString local_backup_dir_;
    QString mono_font_family_;
    QString usb_icon_name_ = QStringLiteral("drive-harddisk");

    QString theme_mode_ = QStringLiteral("system");
    bool is_dark_ = false;
    bool reduced_motion_ = false;
    QString default_export_format_ = QStringLiteral("csv");
    bool dtr_auto_half_day_ = true;
    bool dtr_weekend_as_ot_ = true;
    bool dtr_auto_extra_punch_ot_ = true;
    QPalette system_palette_;
    QString system_icon_theme_;
};

} // namespace bk100
