#pragma once

#include "bk100-app/src/bridge.rs.h"
#include "dialogs.h"

#include <QString>
#include <QWidget>

class QCheckBox;
class QDateEdit;
class QLabel;
class QLineEdit;
class QListWidget;
class QPushButton;
class QStackedWidget;
class QTableWidget;

namespace bk100 {

class DtrTab : public QWidget {
public:
    explicit DtrTab(QWidget* parent = nullptr);

    bool loadAttlogPath(const QString& file_path);
    void refreshFromRust(bool reset_dates_if_new_file = true);
    void applyTheme(ThemeMode mode);

    // Accessors for headless verification and click-through QA.
    const DtrSnapshot& snapshot() const { return snapshot_; }
    QStackedWidget* mainStack() const { return stack_; }
    QTableWidget* dtrTable() const { return table_; }
    QCheckBox* issuesOnlyCheck() const { return issues_only_chk_; }
    QLineEdit* searchEdit() const { return search_edit_; }
    QPushButton* exportDailyButton() const { return export_daily_btn_; }
    QPushButton* exportRawButton() const { return export_raw_btn_; }
    QPushButton* issueBannerButton() const { return issue_banner_btn_; }
    QPushButton* issuesToggleButton() const { return issues_toggle_btn_; }
    QWidget* issuesDrawer() const { return issues_drawer_; }

    void setIssuesExpanded(bool expanded);
    bool exportDailyCsvToPath(const QString& target_path);
    bool exportRawCsvToPath(const QString& target_path);

private:
    void buildUi();
    void onOpenAttlogFile();
    void onExportDailyCsv();
    void onExportRawCsv();
    QString fromDateString() const;
    QString toDateString() const;

    ThemeMode theme_ = ThemeMode::Light;
    DtrSnapshot snapshot_;
    QString last_source_path_;

    QLineEdit* file_edit_ = nullptr;
    QPushButton* open_file_btn_ = nullptr;
    QLabel* summary_label_ = nullptr;

    QDateEdit* from_date_edit_ = nullptr;
    QDateEdit* to_date_edit_ = nullptr;
    QLineEdit* search_edit_ = nullptr;
    QCheckBox* issues_only_chk_ = nullptr;
    QPushButton* export_raw_btn_ = nullptr;
    QPushButton* export_daily_btn_ = nullptr;

    QPushButton* issue_banner_btn_ = nullptr;
    QStackedWidget* stack_ = nullptr;
    QTableWidget* table_ = nullptr;
    QLabel* error_detail_label_ = nullptr;

    QPushButton* issues_toggle_btn_ = nullptr;
    QWidget* issues_drawer_ = nullptr;
    QListWidget* issues_list_ = nullptr;
};

} // namespace bk100
