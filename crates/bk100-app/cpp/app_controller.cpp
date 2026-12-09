#include "app_controller.h"

#include <QApplication>
#include <QClipboard>
#include <QDesktopServices>
#include <QDir>
#include <QEvent>
#include <QFileDialog>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QIcon>
#include <QMap>
#include <QPalette>
#include <QStandardPaths>
#include <QStyleHints>
#include <QWindow>
#include <vector>

namespace bk100 {

namespace {

QString r2q(const rust::String& s) {
    return QString::fromUtf8(s.data(), static_cast<int>(s.size()));
}

} // namespace

AppController::AppController(const QString& initial_folder, QObject* parent)
    : QObject(parent),
      settings_(QStringLiteral("DPWH-RIX"), QStringLiteral("ZKTeco-BK100Pro")),
      system_palette_(QApplication::palette()),
      system_icon_theme_(QIcon::themeName()) {
    local_backup_dir_ = r2q(rust_local_backup_dir());
    mono_font_family_ = QFontDatabase::systemFont(QFontDatabase::FixedFont).family();
    for (const char* candidate : {
             "drive-removable-media-usb-pendrive",
             "drive-removable-media-usb",
             "drive-removable-media",
             "drive-harddisk",
         }) {
        const QString name = QString::fromLatin1(candidate);
        if (QIcon::hasThemeIcon(name)) {
            usb_icon_name_ = name;
            break;
        }
    }

    theme_mode_ = settings_.value(QStringLiteral("themeMode"), QStringLiteral("system")).toString();
    if (theme_mode_ != QLatin1String("light") && theme_mode_ != QLatin1String("dark")) {
        theme_mode_ = QStringLiteral("system");
    }
    reduced_motion_ = settings_.value(QStringLiteral("reducedMotion"), false).toBool();
    default_export_format_ =
        settings_.value(QStringLiteral("defaultExportFormat"), QStringLiteral("csv")).toString();
    if (default_export_format_ != QLatin1String("xlsx")) {
        default_export_format_ = QStringLiteral("csv");
    }
    dtr_auto_half_day_ = settings_.value(QStringLiteral("dtrAutoHalfDay"), true).toBool();
    dtr_weekend_as_ot_ = settings_.value(QStringLiteral("dtrWeekendAsOt"), true).toBool();
    dtr_auto_extra_punch_ot_ =
        settings_.value(QStringLiteral("dtrAutoExtraPunchOt"), true).toBool();

    if (auto* hints = QGuiApplication::styleHints()) {
        connect(hints, &QStyleHints::colorSchemeChanged, this, [this](Qt::ColorScheme) {
            if (theme_mode_ == QLatin1String("system")) {
                applyColorScheme();
            }
        });
    }
    applyColorScheme();

    detectDrives();
    if (!initial_folder.trimmed().isEmpty()) {
        loadFolder(initial_folder);
    } else {
        refreshAllSnapshots(true);
    }
}

void AppController::applyColorScheme() {
    bool next_dark = false;
    if (auto* hints = QGuiApplication::styleHints()) {
#if QT_VERSION >= QT_VERSION_CHECK(6, 8, 0)
        if (theme_mode_ == QLatin1String("dark")) {
            hints->setColorScheme(Qt::ColorScheme::Dark);
            next_dark = true;
        } else if (theme_mode_ == QLatin1String("light")) {
            hints->setColorScheme(Qt::ColorScheme::Light);
            next_dark = false;
        } else {
            hints->unsetColorScheme();
            next_dark = (hints->colorScheme() == Qt::ColorScheme::Dark);
        }
#else
        if (theme_mode_ == QLatin1String("dark")) {
            next_dark = true;
        } else if (theme_mode_ == QLatin1String("light")) {
            next_dark = false;
        } else {
            next_dark = (hints->colorScheme() == Qt::ColorScheme::Dark);
        }
#endif
    }

    // Apply complete QPalette across Active, Inactive, and Disabled groups via QApplication
    // so every Qt Quick Control (ToolBar, Button, ComboBox, CheckBox, GroupBox, Label, Menu) updates.
    QPalette active_pal = system_palette_;
    if (theme_mode_ == QLatin1String("system")) {
        active_pal = system_palette_;
        // Qt 6 Fusion uses BrightText for highlighted/checked button icons while keeping a
        // light button surface; match ButtonText in light themes so icons stay readable.
        if (!next_dark) {
            active_pal.setColor(
                QPalette::BrightText, active_pal.color(QPalette::Active, QPalette::ButtonText));
        }
    } else if (next_dark) {
        QPalette p;
        const QColor window_bg(0x1F, 0x24, 0x2B);
        const QColor base_bg(0x15, 0x19, 0x1E);
        const QColor alt_bg(0x1C, 0x21, 0x28);
        const QColor button_bg(0x2B, 0x31, 0x3A);
        const QColor text_fg(0xF3, 0xF4, 0xF6);
        const QColor muted_fg(0x9C, 0xA3, 0xAF);
        const QColor disabled_fg(0x6B, 0x72, 0x80);
        const QColor accent_bg(0x25, 0x63, 0xEB);

        p.setColor(QPalette::Window, window_bg);
        p.setColor(QPalette::WindowText, text_fg);
        p.setColor(QPalette::Base, base_bg);
        p.setColor(QPalette::AlternateBase, alt_bg);
        p.setColor(QPalette::ToolTipBase, QColor(0x26, 0x2B, 0x33));
        p.setColor(QPalette::ToolTipText, text_fg);
        p.setColor(QPalette::Text, text_fg);
        p.setColor(QPalette::Button, button_bg);
        p.setColor(QPalette::ButtonText, text_fg);
        p.setColor(QPalette::BrightText, Qt::white);
        p.setColor(QPalette::Light, QColor(0x4B, 0x55, 0x63));
        p.setColor(QPalette::Midlight, QColor(0x3B, 0x42, 0x4D));
        p.setColor(QPalette::Mid, QColor(0x52, 0x5B, 0x68));
        p.setColor(QPalette::Dark, QColor(0x3F, 0x47, 0x54));
        p.setColor(QPalette::Shadow, QColor(0x0B, 0x0D, 0x10));
        p.setColor(QPalette::Highlight, accent_bg);
        p.setColor(QPalette::HighlightedText, Qt::white);
        p.setColor(QPalette::Link, QColor(0x60, 0xA5, 0xFA));
        p.setColor(QPalette::LinkVisited, QColor(0x93, 0xC5, 0xFD));
        p.setColor(QPalette::PlaceholderText, muted_fg);
#if QT_VERSION >= QT_VERSION_CHECK(6, 6, 0)
        p.setColor(QPalette::Accent, accent_bg);
#endif
        p.setColor(QPalette::Disabled, QPalette::WindowText, disabled_fg);
        p.setColor(QPalette::Disabled, QPalette::Text, disabled_fg);
        p.setColor(QPalette::Disabled, QPalette::ButtonText, disabled_fg);
        p.setColor(QPalette::Disabled, QPalette::Button, QColor(0x23, 0x28, 0x30));
        p.setColor(QPalette::Disabled, QPalette::Base, QColor(0x1A, 0x1E, 0x24));
        p.setColor(QPalette::Disabled, QPalette::Highlight, QColor(0x37, 0x41, 0x51));
        active_pal = p;
    } else {
        QPalette p;
        const QColor window_bg(0xEF, 0xEF, 0xEF);
        const QColor text_fg(0x11, 0x18, 0x27);
        const QColor muted_fg(0x4B, 0x55, 0x63);
        const QColor disabled_fg(0x9C, 0xA3, 0xAF);
        const QColor accent_bg(0x1D, 0x4E, 0xD8);

        p.setColor(QPalette::Window, window_bg);
        p.setColor(QPalette::WindowText, text_fg);
        p.setColor(QPalette::Base, Qt::white);
        p.setColor(QPalette::AlternateBase, QColor(0xF8, 0xFA, 0xFC));
        p.setColor(QPalette::ToolTipBase, Qt::white);
        p.setColor(QPalette::ToolTipText, text_fg);
        p.setColor(QPalette::Text, text_fg);
        p.setColor(QPalette::Button, window_bg);
        p.setColor(QPalette::ButtonText, text_fg);
        p.setColor(QPalette::BrightText, text_fg);
        p.setColor(QPalette::Light, Qt::white);
        p.setColor(QPalette::Midlight, QColor(0xE5, 0xE7, 0xEB));
        p.setColor(QPalette::Mid, QColor(0xD1, 0xD5, 0xDB));
        p.setColor(QPalette::Dark, QColor(0x9C, 0xA3, 0xAF));
        p.setColor(QPalette::Shadow, QColor(0x6B, 0x72, 0x80));
        p.setColor(QPalette::Highlight, accent_bg);
        p.setColor(QPalette::HighlightedText, Qt::white);
        p.setColor(QPalette::Link, accent_bg);
        p.setColor(QPalette::LinkVisited, QColor(0x43, 0x38, 0xCA));
        p.setColor(QPalette::PlaceholderText, muted_fg);
#if QT_VERSION >= QT_VERSION_CHECK(6, 6, 0)
        p.setColor(QPalette::Accent, accent_bg);
#endif
        p.setColor(QPalette::Disabled, QPalette::WindowText, disabled_fg);
        p.setColor(QPalette::Disabled, QPalette::Text, disabled_fg);
        p.setColor(QPalette::Disabled, QPalette::ButtonText, disabled_fg);
        active_pal = p;
    }

#ifndef Q_OS_WIN
    if (theme_mode_ == QLatin1String("system")) {
        if (!system_icon_theme_.isEmpty()) {
            QIcon::setThemeName(system_icon_theme_);
        }
    } else if (next_dark) {
        if (QDir(QStringLiteral("/usr/share/icons/breeze-dark")).exists()) {
            QIcon::setThemeName(QStringLiteral("breeze-dark"));
        }
    } else {
        if (QDir(QStringLiteral("/usr/share/icons/breeze")).exists()) {
            QIcon::setThemeName(QStringLiteral("breeze"));
        }
    }
#endif

    QApplication::setPalette(active_pal);
    for (QWindow* win : QGuiApplication::allWindows()) {
        QEvent ev(QEvent::ApplicationPaletteChange);
        QCoreApplication::sendEvent(win, &ev);
    }

    if (is_dark_ != next_dark) {
        is_dark_ = next_dark;
    }
    emit settingsChanged();
}

void AppController::setThemeMode(const QString& mode) {
    const QString norm = (mode == QLatin1String("light") || mode == QLatin1String("dark"))
                             ? mode
                             : QStringLiteral("system");
    if (theme_mode_ == norm) {
        return;
    }
    theme_mode_ = norm;
    settings_.setValue(QStringLiteral("themeMode"), theme_mode_);
    applyColorScheme();
}

void AppController::reapplyTheme() {
    applyColorScheme();
}

void AppController::setReducedMotion(bool reduced) {
    if (reduced_motion_ == reduced) {
        return;
    }
    reduced_motion_ = reduced;
    settings_.setValue(QStringLiteral("reducedMotion"), reduced_motion_);
    emit settingsChanged();
}

void AppController::setDefaultExportFormat(const QString& fmt) {
    const QString norm =
        (fmt == QLatin1String("xlsx")) ? QStringLiteral("xlsx") : QStringLiteral("csv");
    if (default_export_format_ == norm) {
        return;
    }
    default_export_format_ = norm;
    settings_.setValue(QStringLiteral("defaultExportFormat"), default_export_format_);
    emit settingsChanged();
}

void AppController::setDtrAutoHalfDay(bool enabled) {
    if (dtr_auto_half_day_ == enabled) {
        return;
    }
    dtr_auto_half_day_ = enabled;
    settings_.setValue(QStringLiteral("dtrAutoHalfDay"), dtr_auto_half_day_);
    emit settingsChanged();
    refreshDtrSnapshot(false);
}

void AppController::setDtrWeekendAsOt(bool enabled) {
    if (dtr_weekend_as_ot_ == enabled) {
        return;
    }
    dtr_weekend_as_ot_ = enabled;
    settings_.setValue(QStringLiteral("dtrWeekendAsOt"), dtr_weekend_as_ot_);
    emit settingsChanged();
    refreshDtrSnapshot(false);
}

void AppController::setDtrAutoExtraPunchOt(bool enabled) {
    if (dtr_auto_extra_punch_ot_ == enabled) {
        return;
    }
    dtr_auto_extra_punch_ot_ = enabled;
    settings_.setValue(QStringLiteral("dtrAutoExtraPunchOt"), dtr_auto_extra_punch_ot_);
    emit settingsChanged();
    refreshDtrSnapshot(false);
}

QString AppController::urlToLocalFile(const QUrl& url) const {
    if (url.isLocalFile()) {
        return url.toLocalFile();
    }
    return url.toString();
}

QString AppController::pickFolder(const QString& title, const QString& start_dir) {
    const QString initial = !start_dir.trimmed().isEmpty()
                                ? start_dir.trimmed()
                                : (!folder_path_.isEmpty() ? folder_path_ : QDir::homePath());
    return QFileDialog::getExistingDirectory(
        nullptr, title, initial, QFileDialog::ShowDirsOnly | QFileDialog::DontResolveSymlinks);
}

QString AppController::pickOpenFile(
    const QString& title,
    const QString& filter,
    const QString& start_dir) {
    const QString initial = !start_dir.trimmed().isEmpty()
                                ? start_dir.trimmed()
                                : (!folder_path_.isEmpty() ? folder_path_ : QDir::homePath());
    return QFileDialog::getOpenFileName(nullptr, title, initial, filter);
}

QString AppController::pickSaveFile(
    const QString& title,
    const QString& default_name,
    const QString& filter) {
    QString base_dir = QStandardPaths::writableLocation(QStandardPaths::DocumentsLocation);
    if (base_dir.isEmpty()) {
        base_dir = QDir::homePath();
    }
    const QString initial = QDir(base_dir).filePath(default_name);
    return QFileDialog::getSaveFileName(nullptr, title, initial, filter);
}

void AppController::openLocalBackupFolder() {
    QDir().mkpath(local_backup_dir_);
    QDesktopServices::openUrl(QUrl::fromLocalFile(local_backup_dir_));
}

int AppController::utf8ByteLength(const QString& text) const {
    return text.toUtf8().size();
}

void AppController::copyToClipboard(const QString& text) const {
    if (auto* cb = QGuiApplication::clipboard()) {
        cb->setText(text);
    }
}

void AppController::clearStatusNotice() {
    if (status_notice_.isEmpty()) {
        return;
    }
    status_notice_.clear();
    emit statusNoticeChanged();
}

void AppController::setNotice(const QString& severity, const QString& message) {
    status_notice_severity_ = severity;
    status_notice_ = message;
    emit statusNoticeChanged();
}

QVariantMap AppController::actionToMap(const ActionResult& res) {
    return {
        {QStringLiteral("ok"), res.ok},
        {QStringLiteral("message"), r2q(res.message)},
        {QStringLiteral("backupPath"), r2q(res.backup_path)},
        {QStringLiteral("savedPath"), r2q(res.saved_path)},
    };
}

void AppController::detectDrives() {
    drive_list_model_.setRows(rust_detect_usb_drives());
}

void AppController::resetDtrFilters() {
    dtr_from_date_.clear();
    dtr_to_date_.clear();
    dtr_query_.clear();
    dtr_employee_index_ = 0;
    dtr_issues_only_ = false;
    dtr_selected_month_index_ = 0;
    dtr_selected_month_is_upcoming_ = false;
    dtr_selected_month_label_.clear();
}

void AppController::applySelectedMonthIndex(int month_index) {
    if (month_index < 0 || month_index >= dtr_month_options_.size()) {
        dtr_selected_month_index_ = 0;
        dtr_from_date_.clear();
        dtr_to_date_.clear();
        dtr_selected_month_is_upcoming_ = false;
        dtr_selected_month_label_.clear();
        return;
    }
    dtr_selected_month_index_ = month_index;
    dtr_from_date_ = dtr_month_starts_[month_index];
    dtr_to_date_ = dtr_month_ends_[month_index];
    dtr_selected_month_is_upcoming_ = dtr_month_upcoming_[month_index];
    dtr_selected_month_label_ = dtr_month_clean_labels_[month_index];
}

QVariantMap AppController::loadFolder(const QString& folder) {
    const ActionResult res = rust_load_folder(folder.toStdString());
    resetDtrFilters();
    refreshAllSnapshots(true);
    if (!res.ok) {
        setNotice(QStringLiteral("error"), r2q(res.message));
    } else {
        clearStatusNotice();
    }
    return actionToMap(res);
}

QVariantMap AppController::createNewUserDat(const QString& folder) {
    const ActionResult res = rust_create_new_user_dat(folder.toStdString());
    resetDtrFilters();
    refreshAllSnapshots(true);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::reloadFolder() {
    if (folder_path_.isEmpty()) {
        detectDrives();
        return {
            {QStringLiteral("ok"), false},
            {QStringLiteral("message"), QStringLiteral("Select a USB drive or folder first.")},
        };
    }
    return loadFolder(folder_path_);
}

void AppController::clearSession() {
    rust_clear_session();
    resetDtrFilters();
    clearStatusNotice();
    refreshAllSnapshots(true);
}

void AppController::setEmployeeSearch(const QString& query) {
    employee_model_.setSearchQuery(query);
}

void AppController::setEmployeeSort(const QString& column, bool ascending) {
    employee_model_.setSortColumn(column, ascending);
}

QVariantMap AppController::validateDraft(
    bool is_edit,
    int existing_uid,
    int uid,
    const QString& user_id,
    const QString& name,
    int privilege,
    const QString& password,
    const QString& card_str,
    int group) const {
    const DraftValidationResult res = rust_validate_draft(
        is_edit,
        static_cast<std::uint16_t>(existing_uid),
        static_cast<std::uint16_t>(uid),
        user_id.toStdString(),
        name.toStdString(),
        static_cast<std::uint8_t>(privilege),
        password.toStdString(),
        card_str.toStdString(),
        static_cast<std::uint8_t>(group));
    return {
        {QStringLiteral("hasErrors"), res.has_errors},
        {QStringLiteral("hasWarnings"), res.has_warnings},
        {QStringLiteral("summary"), r2q(res.summary)},
    };
}

QVariantMap AppController::addEmployee(
    int uid,
    const QString& user_id,
    const QString& name,
    const QString& full_legal_name,
    int privilege,
    const QString& password,
    const QString& card_str,
    int group) {
    const ActionResult res = rust_add_employee(
        static_cast<std::uint16_t>(uid),
        user_id.toStdString(),
        name.toStdString(),
        full_legal_name.toStdString(),
        static_cast<std::uint8_t>(privilege),
        password.toStdString(),
        card_str.toStdString(),
        static_cast<std::uint8_t>(group));
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::editEmployee(
    int original_uid,
    const QString& user_id,
    const QString& name,
    const QString& full_legal_name,
    int privilege,
    const QString& password,
    const QString& card_str,
    int group) {
    const ActionResult res = rust_edit_employee(
        static_cast<std::uint16_t>(original_uid),
        user_id.toStdString(),
        name.toStdString(),
        full_legal_name.toStdString(),
        static_cast<std::uint8_t>(privilege),
        password.toStdString(),
        card_str.toStdString(),
        static_cast<std::uint8_t>(group));
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::removeEmployee(int uid) {
    const ActionResult res = rust_remove_employee(static_cast<std::uint16_t>(uid));
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::removeEmployees(const QVariantList& uids) {
    std::vector<std::uint16_t> raw_uids;
    raw_uids.reserve(static_cast<std::size_t>(uids.size()));
    for (const QVariant& v : uids) {
        const int u = v.toInt();
        if (u > 0 && u <= 65535) {
            raw_uids.push_back(static_cast<std::uint16_t>(u));
        }
    }
    const ActionResult res =
        rust_remove_employees(rust::Slice<const std::uint16_t>(raw_uids.data(), raw_uids.size()));
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::undo() {
    const ActionResult res = rust_undo();
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("warning"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::saveToUsb(const QString& target_dir) {
    const ActionResult res = rust_save_to_usb(target_dir.toStdString());
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::previewCsv(const QString& csv_path) {
    const CsvPreviewResult res = rust_preview_csv(csv_path.toStdString());
    csv_preview_model_.setRows(res.rows);
    return {
        {QStringLiteral("ok"), res.ok},
        {QStringLiteral("errorMessage"), r2q(res.error_message)},
        {QStringLiteral("addedCount"), static_cast<int>(res.added_count)},
        {QStringLiteral("updatedCount"), static_cast<int>(res.updated_count)},
        {QStringLiteral("errorCount"), static_cast<int>(res.error_count)},
        {QStringLiteral("usedLatin1Fallback"), res.used_latin1_fallback},
        {QStringLiteral("hasBlockingConflicts"), res.has_blocking_conflicts},
        {QStringLiteral("conflictSummary"), r2q(res.conflict_summary)},
    };
}

QVariantMap AppController::commitCsv() {
    const ActionResult res = rust_commit_csv();
    csv_preview_model_.clear();
    refreshAllSnapshots(false);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::exportCsvTemplate(const QString& target_path) {
    const ActionResult res = rust_export_csv_template(target_path.toStdString());
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::loadAttlog(const QString& path) {
    const ActionResult res = rust_load_attlog(path.toStdString());
    resetDtrFilters();
    refreshAllSnapshots(true);
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

void AppController::clearAttlog() {
    rust_clear_attlog();
    resetDtrFilters();
    refreshAllSnapshots(true);
}

void AppController::selectDtrMonth(int month_index) {
    if (month_index < 0 || month_index >= dtr_month_options_.size()) {
        return;
    }
    applySelectedMonthIndex(month_index);
    refreshDtrSnapshot(false);
}

void AppController::refreshDtr(
    int month_index,
    const QString& query,
    int employee_index,
    bool issues_only) {
    if (month_index >= 0 && month_index < dtr_month_options_.size()) {
        applySelectedMonthIndex(month_index);
    }
    dtr_query_ = query.trimmed();
    dtr_employee_index_ = employee_index;
    dtr_issues_only_ = issues_only;
    refreshDtrSnapshot(false);
}

void AppController::setDtrSort(const QString& column, bool ascending) {
    dtr_model_.setSortColumn(column, ascending);
}

QVariantMap AppController::exportData(
    const QString& dataset_key,
    const QString& format_key,
    const QString& target_path) {
    ActionResult res{false, rust::String("Unsupported export option."), rust::String(), rust::String()};
    const std::string path_str = target_path.toStdString();
    const bool is_xlsx = (format_key == QLatin1String("xlsx"));

    const QString selected_id = (dtr_employee_index_ > 0 &&
                                 dtr_employee_index_ < dtr_employee_index_ids_.size())
                                    ? dtr_employee_index_ids_[dtr_employee_index_]
                                    : QString();
    const QString active_query = selected_id.isEmpty() ? dtr_query_ : selected_id;

    if (dataset_key == QLatin1String("employees")) {
        res = is_xlsx ? rust_export_roster_xlsx(path_str) : rust_export_csv(path_str);
    } else if (dataset_key == QLatin1String("dtr_daily")) {
        res = is_xlsx
                  ? rust_export_dtr_daily_xlsx(
                        dtr_from_date_.toStdString(),
                        dtr_to_date_.toStdString(),
                        active_query.toStdString(),
                        dtr_issues_only_,
                        dtr_auto_half_day_,
                        dtr_weekend_as_ot_,
                        dtr_auto_extra_punch_ot_,
                        path_str)
                  : rust_export_dtr_daily_csv(
                        dtr_from_date_.toStdString(),
                        dtr_to_date_.toStdString(),
                        active_query.toStdString(),
                        dtr_issues_only_,
                        dtr_auto_half_day_,
                        dtr_weekend_as_ot_,
                        dtr_auto_extra_punch_ot_,
                        path_str);
    } else if (dataset_key == QLatin1String("dtr_raw")) {
        res = is_xlsx
                  ? rust_export_dtr_raw_xlsx(
                        dtr_from_date_.toStdString(),
                        dtr_to_date_.toStdString(),
                        active_query.toStdString(),
                        path_str)
                  : rust_export_dtr_raw_csv(
                        dtr_from_date_.toStdString(),
                        dtr_to_date_.toStdString(),
                        active_query.toStdString(),
                        path_str);
    } else if (dataset_key == QLatin1String("dpwh_dtr")) {
        res = rust_export_dpwh_dtr_folder(
            dtr_from_date_.toStdString(),
            dtr_to_date_.toStdString(),
            active_query.toStdString(),
            dtr_issues_only_,
            dtr_auto_half_day_,
            dtr_weekend_as_ot_,
            dtr_auto_extra_punch_ot_,
            path_str);
    }

    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::exportDpwhTemplateXls(const QString& target_path) {
    const ActionResult res = rust_export_dpwh_template_xls(target_path.toStdString());
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

QVariantMap AppController::exportDiagnosticReport(const QString& target_path) {
    const ActionResult res = rust_export_diagnostic_report(target_path.toStdString());
    setNotice(res.ok ? QStringLiteral("ready") : QStringLiteral("error"), r2q(res.message));
    return actionToMap(res);
}

void AppController::refreshAllSnapshots(bool rebuild_dtr_index) {
    refreshSessionSnapshot();
    refreshDtrSnapshot(rebuild_dtr_index);
    refreshConfigSnapshot();
}

void AppController::refreshSessionSnapshot() {
    const SessionSnapshot snap = rust_get_snapshot();
    view_state_ = r2q(snap.view_state);
    is_new_database_ = snap.is_new_database;
    folder_path_ = r2q(snap.folder_path);
    folder_display_ = r2q(snap.folder_display);
    summary_text_ = r2q(snap.summary_text);
    error_message_ = r2q(snap.error_message);
    is_dirty_ = snap.is_dirty;
    can_undo_ = snap.can_undo;
    can_save_ = snap.can_save;
    error_count_ = static_cast<int>(snap.error_count);
    warning_count_ = static_cast<int>(snap.warning_count);
    employee_count_ = static_cast<int>(snap.employees.size());
    next_safe_uid_ = static_cast<int>(snap.next_safe_uid);
    suggested_user_id_ = r2q(snap.suggested_user_id);
    device_serial_ = r2q(snap.device_serial);
    backup_timestamp_ = r2q(snap.backup_timestamp);
    fp101_status_ = r2q(snap.fp10_1_status);

    employee_model_.setRows(snap.employees);
    finding_model_.setRows(snap.findings);
    preflight_model_.setRows(snap.preflight);
    file_inventory_model_.setRows(snap.files);
    emit sessionChanged();
}

void AppController::refreshDtrSnapshot(bool rebuild_index) {
    if (rebuild_index) {
        const DtrSnapshot all_snap = rust_get_dtr_snapshot(
            "", "", "", false, dtr_auto_half_day_, dtr_weekend_as_ot_, dtr_auto_extra_punch_ot_);
        QMap<QString, QString> unique_emp;
        for (const auto& r : all_snap.daily_rows) {
            const QString id = r2q(r.employee_id);
            const QString name = r2q(r.employee_name);
            if (!unique_emp.contains(id)) {
                unique_emp.insert(id, name);
            }
        }
        dtr_employee_index_options_ = QStringList{QStringLiteral("All Employees")};
        dtr_employee_index_ids_ = QStringList{QString()};
        for (auto it = unique_emp.constBegin(); it != unique_emp.constEnd(); ++it) {
            dtr_employee_index_options_.push_back(
                QStringLiteral("%1 - %2").arg(it.key(), it.value()));
            dtr_employee_index_ids_.push_back(it.key());
        }

        dtr_month_options_.clear();
        dtr_month_clean_labels_.clear();
        dtr_month_starts_.clear();
        dtr_month_ends_.clear();
        dtr_month_upcoming_.clear();
        dtr_latest_month_label_.clear();

        for (const auto& m : all_snap.available_months) {
            dtr_month_options_.push_back(r2q(m.label));
            dtr_month_clean_labels_.push_back(r2q(m.clean_label));
            dtr_month_starts_.push_back(r2q(m.start_date));
            dtr_month_ends_.push_back(r2q(m.end_date));
            dtr_month_upcoming_.push_back(m.is_upcoming);
        }
        if (!all_snap.available_months.empty()) {
            dtr_month_options_.push_back(QStringLiteral("All Months"));
            dtr_month_clean_labels_.push_back(QStringLiteral("All Months"));
            dtr_month_starts_.push_back(QString());
            dtr_month_ends_.push_back(QString());
            dtr_month_upcoming_.push_back(false);
        }

        if (all_snap.available_months.size() >= 2) {
            dtr_latest_month_label_ = dtr_month_clean_labels_[1];
            applySelectedMonthIndex(1);
        } else {
            applySelectedMonthIndex(0);
        }
    }

    QString exact_emp_id;
    if (dtr_employee_index_ > 0 && dtr_employee_index_ < dtr_employee_index_ids_.size()) {
        exact_emp_id = dtr_employee_index_ids_[dtr_employee_index_];
    }

    const DtrSnapshot snap = rust_get_dtr_snapshot(
        dtr_from_date_.toStdString(),
        dtr_to_date_.toStdString(),
        dtr_query_.toStdString(),
        dtr_issues_only_,
        dtr_auto_half_day_,
        dtr_weekend_as_ot_,
        dtr_auto_extra_punch_ot_);

    dtr_view_state_ = r2q(snap.view_state);
    dtr_source_path_ = r2q(snap.source_path);
    dtr_summary_text_ = r2q(snap.summary_text);
    dtr_error_message_ = r2q(snap.error_message);
    dtr_min_date_ = r2q(snap.min_date);
    dtr_max_date_ = r2q(snap.max_date);
    dtr_total_punches_ = static_cast<int>(snap.total_punches);
    dtr_issue_count_ = static_cast<int>(snap.issue_count);

    dtr_model_.setRows(snap.daily_rows, exact_emp_id);
    dtr_issue_model_.setRows(snap.issues);
    emit dtrChanged();
}

void AppController::refreshConfigSnapshot() {
    const ConfigSnapshot snap = rust_get_config_snapshot();
    config_view_state_ = r2q(snap.view_state);
    config_summary_text_ = r2q(snap.summary_text);
    config_device_serial_ = r2q(snap.device_serial);
    config_backup_status_ = r2q(snap.backup_status);

    config_capacity_lines_.clear();
    for (const auto& s : snap.capacity_lines) {
        config_capacity_lines_.push_back(r2q(s));
    }
    config_role_lines_.clear();
    for (const auto& s : snap.role_lines) {
        config_role_lines_.push_back(r2q(s));
    }
    config_check_model_.setRows(snap.checks);
    emit configChanged();
}

} // namespace bk100
