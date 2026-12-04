#include "dtr_tab.h"

#include <QCheckBox>
#include <QDate>
#include <QDateEdit>
#include <QFileDialog>
#include <QFont>
#include <QFrame>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMessageBox>
#include <QPushButton>
#include <QStackedWidget>
#include <QTableWidget>
#include <QVBoxLayout>

namespace bk100 {

DtrTab::DtrTab(QWidget* parent)
    : QWidget(parent) {
    buildUi();
    refreshFromRust(true);
}

void DtrTab::buildUi() {
    auto* root = new QVBoxLayout(this);
    root->setContentsMargins(0, 8, 0, 0);
    root->setSpacing(10);

    // Top attendance file bar
    auto* top_panel = new QFrame();
    top_panel->setObjectName("surfacePanel");
    auto* top_vbox = new QVBoxLayout(top_panel);
    top_vbox->setContentsMargins(12, 10, 12, 10);
    top_vbox->setSpacing(6);

    auto* file_row = new QHBoxLayout();
    file_row->setSpacing(8);

    auto* file_lbl = new QLabel("Attendance File:");
    file_lbl->setStyleSheet("QLabel { background-color: transparent; }");
    QFont heading_font = file_lbl->font();
    heading_font.setWeight(QFont::Medium);
    file_lbl->setFont(heading_font);

    file_edit_ = new QLineEdit();
    file_edit_->setReadOnly(true);
    file_edit_->setPlaceholderText("No attlog.dat file loaded");
    file_edit_->setAccessibleName("Active attendance log file path");

    open_file_btn_ = new QPushButton("Open Attendance File...");
    open_file_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(open_file_btn_, &QPushButton::clicked, this, [this]() { onOpenAttlogFile(); });

    file_row->addWidget(file_lbl);
    file_row->addWidget(file_edit_, 1);
    file_row->addWidget(open_file_btn_);
    top_vbox->addLayout(file_row);

    summary_label_ = new QLabel("No attendance log loaded");
    summary_label_->setStyleSheet("QLabel { background-color: transparent; }");
    QFont caption_font = summary_label_->font();
    caption_font.setPointSize(std::max(9, caption_font.pointSize() - 1));
    summary_label_->setFont(caption_font);
    top_vbox->addWidget(summary_label_);

    root->addWidget(top_panel);

    // Filter + export action strip
    auto* filter_row = new QHBoxLayout();
    filter_row->setSpacing(8);

    auto* from_lbl = new QLabel("From:");
    from_lbl->setStyleSheet("QLabel { background-color: transparent; }");
    from_date_edit_ = new QDateEdit(QDate::currentDate());
    from_date_edit_->setDisplayFormat("yyyy-MM-dd");
    from_date_edit_->setCalendarPopup(true);
    from_date_edit_->setAccessibleName("Filter start date");
    QObject::connect(from_date_edit_, &QDateEdit::dateChanged, this, [this](const QDate&) {
        refreshFromRust(false);
    });

    auto* to_lbl = new QLabel("To:");
    to_lbl->setStyleSheet("QLabel { background-color: transparent; }");
    to_date_edit_ = new QDateEdit(QDate::currentDate());
    to_date_edit_->setDisplayFormat("yyyy-MM-dd");
    to_date_edit_->setCalendarPopup(true);
    to_date_edit_->setAccessibleName("Filter end date");
    QObject::connect(to_date_edit_, &QDateEdit::dateChanged, this, [this](const QDate&) {
        refreshFromRust(false);
    });

    search_edit_ = new QLineEdit();
    search_edit_->setPlaceholderText("Search by Employee ID or Name");
    search_edit_->setClearButtonEnabled(true);
    search_edit_->setAccessibleName("Search DTR by Employee ID or Name");
    QObject::connect(search_edit_, &QLineEdit::textChanged, this, [this](const QString&) {
        refreshFromRust(false);
    });

    issues_only_chk_ = new QCheckBox("Show issues only");
    issues_only_chk_->setCursor(Qt::PointingHandCursor);
    QObject::connect(issues_only_chk_, &QCheckBox::toggled, this, [this](bool) {
        refreshFromRust(false);
    });

    export_raw_btn_ = new QPushButton("Export Raw CSV...");
    export_raw_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(export_raw_btn_, &QPushButton::clicked, this, [this]() { onExportRawCsv(); });

    export_daily_btn_ = new QPushButton("Export DTR to CSV");
    export_daily_btn_->setObjectName("primaryButton");
    export_daily_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(export_daily_btn_, &QPushButton::clicked, this, [this]() { onExportDailyCsv(); });

    filter_row->addWidget(from_lbl);
    filter_row->addWidget(from_date_edit_);
    filter_row->addWidget(to_lbl);
    filter_row->addWidget(to_date_edit_);
    filter_row->addWidget(search_edit_, 1);
    filter_row->addWidget(issues_only_chk_);
    filter_row->addWidget(export_raw_btn_);
    filter_row->addWidget(export_daily_btn_);
    root->addLayout(filter_row);

    // Conditional issue banner
    issue_banner_btn_ = new QPushButton();
    issue_banner_btn_->setCursor(Qt::PointingHandCursor);
    issue_banner_btn_->setVisible(false);
    QObject::connect(issue_banner_btn_, &QPushButton::clicked, this, [this]() {
        setIssuesExpanded(true);
    });
    root->addWidget(issue_banner_btn_);

    // Stacked views: Data (0), Empty (1), Error (2)
    stack_ = new QStackedWidget();

    table_ = new QTableWidget(0, 9);
    table_->setHorizontalHeaderLabels(
        {"Date", "Employee ID", "Employee Name", "AM In", "AM Out", "PM In", "PM Out", "Hours", "Status"});
    table_->setSelectionBehavior(QAbstractItemView::SelectRows);
    table_->setSelectionMode(QAbstractItemView::SingleSelection);
    table_->setEditTriggers(QAbstractItemView::NoEditTriggers);
    table_->setAlternatingRowColors(true);
    table_->verticalHeader()->setVisible(false);
    table_->verticalHeader()->setDefaultSectionSize(30);
    table_->horizontalHeader()->setSectionResizeMode(QHeaderView::ResizeToContents);
    table_->horizontalHeader()->setSectionResizeMode(2, QHeaderView::Stretch);
    table_->setAccessibleName("Daily attendance DTR table");
    stack_->addWidget(table_);

    // Empty state page (transparent labels inside #surfacePanel)
    auto* empty_page = new QFrame();
    empty_page->setObjectName("surfacePanel");
    auto* empty_layout = new QVBoxLayout(empty_page);
    empty_layout->setAlignment(Qt::AlignCenter);
    empty_layout->setSpacing(12);
    auto* empty_title = new QLabel("No attendance log loaded");
    empty_title->setStyleSheet("QLabel { background-color: transparent; }");
    QFont page_h_font = empty_title->font();
    page_h_font.setPointSize(14);
    page_h_font.setWeight(QFont::Medium);
    empty_title->setFont(page_h_font);
    empty_title->setAlignment(Qt::AlignCenter);
    auto* empty_desc = new QLabel(
        "Plug in a USB drive containing attlog.dat or click Open Attendance File.");
    empty_desc->setStyleSheet("QLabel { background-color: transparent; }");
    empty_desc->setAlignment(Qt::AlignCenter);
    empty_desc->setWordWrap(true);
    auto* empty_btn = new QPushButton("Open Attendance File...");
    empty_btn->setObjectName("primaryButton");
    empty_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(empty_btn, &QPushButton::clicked, this, [this]() { onOpenAttlogFile(); });
    empty_layout->addWidget(empty_title);
    empty_layout->addWidget(empty_desc);
    empty_layout->addWidget(empty_btn, 0, Qt::AlignCenter);
    stack_->addWidget(empty_page);

    // Error state page
    auto* error_page = new QFrame();
    error_page->setObjectName("surfacePanel");
    auto* error_layout = new QVBoxLayout(error_page);
    error_layout->setAlignment(Qt::AlignCenter);
    error_layout->setSpacing(12);
    auto* error_title = new QLabel("Could not read attendance log");
    error_title->setStyleSheet("QLabel { background-color: transparent; }");
    error_title->setFont(page_h_font);
    error_title->setAlignment(Qt::AlignCenter);
    error_detail_label_ = new QLabel();
    error_detail_label_->setAlignment(Qt::AlignCenter);
    error_detail_label_->setWordWrap(true);
    auto* err_open_btn = new QPushButton("Open Attendance File...");
    err_open_btn->setObjectName("primaryButton");
    err_open_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(err_open_btn, &QPushButton::clicked, this, [this]() { onOpenAttlogFile(); });
    error_layout->addWidget(error_title);
    error_layout->addWidget(error_detail_label_);
    error_layout->addWidget(err_open_btn, 0, Qt::AlignCenter);
    stack_->addWidget(error_page);

    root->addWidget(stack_, 1);

    // Collapsible DTR Issues & Details drawer
    auto* drawer_bar = new QHBoxLayout();
    issues_toggle_btn_ = new QPushButton("> DTR Issues & Details");
    issues_toggle_btn_->setCursor(Qt::PointingHandCursor);
    issues_toggle_btn_->setCheckable(true);
    issues_toggle_btn_->setChecked(false);
    QObject::connect(issues_toggle_btn_, &QPushButton::toggled, this, [this](bool checked) {
        setIssuesExpanded(checked);
    });
    drawer_bar->addWidget(issues_toggle_btn_);
    drawer_bar->addStretch(1);
    root->addLayout(drawer_bar);

    issues_drawer_ = new QWidget();
    issues_drawer_->setVisible(false);
    auto* drawer_layout = new QVBoxLayout(issues_drawer_);
    drawer_layout->setContentsMargins(0, 0, 0, 0);
    issues_list_ = new QListWidget();
    issues_list_->setMaximumHeight(180);
    drawer_layout->addWidget(issues_list_);
    root->addWidget(issues_drawer_);
}

void DtrTab::setIssuesExpanded(bool expanded) {
    issues_drawer_->setVisible(expanded);
    issues_toggle_btn_->blockSignals(true);
    issues_toggle_btn_->setChecked(expanded);
    issues_toggle_btn_->setText(
        expanded ? "v DTR Issues & Details" : "> DTR Issues & Details");
    issues_toggle_btn_->blockSignals(false);
}

QString DtrTab::fromDateString() const {
    return from_date_edit_->date().toString("yyyy-MM-dd");
}

QString DtrTab::toDateString() const {
    return to_date_edit_->date().toString("yyyy-MM-dd");
}

bool DtrTab::loadAttlogPath(const QString& file_path) {
    const std::string path_std = file_path.toStdString();
    const ActionResult res = rust_load_attlog(path_std);
    refreshFromRust(true);
    return res.ok;
}

void DtrTab::refreshFromRust(bool reset_dates_if_new_file) {
    // When opening a newly loaded attendance file, query unfiltered first so date bounds match min_date..max_date.
    const std::string query_std = search_edit_->text().toStdString();
    const bool issues_only = issues_only_chk_->isChecked();

    snapshot_ = rust_get_dtr_snapshot(
        reset_dates_if_new_file ? "" : fromDateString().toStdString(),
        reset_dates_if_new_file ? "" : toDateString().toStdString(),
        query_std,
        issues_only);

    const QString source = QString::fromStdString(std::string(snapshot_.source_path));
    if (reset_dates_if_new_file && !source.isEmpty() && source != last_source_path_) {
        last_source_path_ = source;
        const QDate min_d = QDate::fromString(
            QString::fromStdString(std::string(snapshot_.min_date)), "yyyy-MM-dd");
        const QDate max_d = QDate::fromString(
            QString::fromStdString(std::string(snapshot_.max_date)), "yyyy-MM-dd");
        if (min_d.isValid() && max_d.isValid()) {
            from_date_edit_->blockSignals(true);
            to_date_edit_->blockSignals(true);
            from_date_edit_->setDate(min_d);
            to_date_edit_->setDate(max_d);
            from_date_edit_->blockSignals(false);
            to_date_edit_->blockSignals(false);
        }
    } else if (source.isEmpty()) {
        last_source_path_.clear();
    }

    const QString view = QString::fromStdString(std::string(snapshot_.view_state));
    file_edit_->setText(source);
    summary_label_->setText(QString::fromStdString(std::string(snapshot_.summary_text)));

    const bool has_loaded = (view == "loaded");
    from_date_edit_->setEnabled(has_loaded);
    to_date_edit_->setEnabled(has_loaded);
    search_edit_->setEnabled(has_loaded);
    issues_only_chk_->setEnabled(has_loaded);
    export_raw_btn_->setEnabled(has_loaded && snapshot_.filtered_punches_count > 0);
    export_daily_btn_->setEnabled(has_loaded && !snapshot_.daily_rows.empty());

    if (view == "empty") {
        issue_banner_btn_->setVisible(false);
        issues_list_->clear();
        stack_->setCurrentIndex(1);
        return;
    }

    if (view == "error") {
        issue_banner_btn_->setVisible(false);
        issues_list_->clear();
        error_detail_label_->setText(QString::fromStdString(std::string(snapshot_.error_message)));
        error_detail_label_->setStyleSheet(statusBoxStyle("error", theme_));
        stack_->setCurrentIndex(2);
        return;
    }

    stack_->setCurrentIndex(0);
    table_->setSortingEnabled(false);
    table_->setRowCount(static_cast<int>(snapshot_.daily_rows.size()));
    for (int r = 0; r < static_cast<int>(snapshot_.daily_rows.size()); ++r) {
        const auto& row = snapshot_.daily_rows[static_cast<size_t>(r)];
        table_->setItem(r, 0, new QTableWidgetItem(QString::fromStdString(std::string(row.date))));
        table_->setItem(r, 1, new QTableWidgetItem(QString::fromStdString(std::string(row.employee_id))));
        table_->setItem(r, 2, new QTableWidgetItem(QString::fromStdString(std::string(row.employee_name))));
        table_->setItem(r, 3, new QTableWidgetItem(QString::fromStdString(std::string(row.am_in))));
        table_->setItem(r, 4, new QTableWidgetItem(QString::fromStdString(std::string(row.am_out))));
        table_->setItem(r, 5, new QTableWidgetItem(QString::fromStdString(std::string(row.pm_in))));
        table_->setItem(r, 6, new QTableWidgetItem(QString::fromStdString(std::string(row.pm_out))));
        table_->setItem(r, 7, new QTableWidgetItem(QString::fromStdString(std::string(row.total_hours))));
        table_->setItem(r, 8, new QTableWidgetItem(QString::fromStdString(std::string(row.status))));
    }
    table_->setSortingEnabled(true);

    issues_list_->clear();
    for (const auto& iss : snapshot_.issues) {
        issues_list_->addItem(
            QString("[Warning] %1").arg(QString::fromStdString(std::string(iss.message))));
    }

    if (snapshot_.issue_count > 0) {
        const QString first_msg = QString::fromStdString(std::string(snapshot_.issues[0].message));
        issue_banner_btn_->setText(
            QString("[Warning] %1 DTR issue(s) found: %2  (Click to view all)")
                .arg(snapshot_.issue_count)
                .arg(first_msg));
        issue_banner_btn_->setVisible(true);
    } else {
        issue_banner_btn_->setVisible(false);
    }
    applyTheme(theme_);
}

void DtrTab::applyTheme(ThemeMode mode) {
    theme_ = mode;
    if (issue_banner_btn_->isVisible()) {
        const QString style =
            (mode == ThemeMode::Dark)
                ? "QPushButton { text-align: left; color: #FCD34D; background-color: #451A03; border: 1px solid #92400E; border-radius: 4px; padding: 8px 10px; font-weight: 600; }"
                : "QPushButton { text-align: left; color: #92400E; background-color: #FFFBEB; border: 1px solid #FCD34D; border-radius: 4px; padding: 8px 10px; font-weight: 600; }";
        issue_banner_btn_->setStyleSheet(style);
    }
    if (error_detail_label_) {
        error_detail_label_->setStyleSheet(statusBoxStyle("error", mode));
    }
}

void DtrTab::onOpenAttlogFile() {
    const QString chosen = QFileDialog::getOpenFileName(
        this,
        "Select BK100 Pro Attendance Log (attlog.dat)",
        file_edit_->text(),
        "Attendance Logs (*attlog*.dat *attlog*.txt *.dat *.txt);;All Files (*)");
    if (chosen.isEmpty()) {
        return;
    }
    loadAttlogPath(chosen);
}

bool DtrTab::exportDailyCsvToPath(const QString& target_path) {
    const ActionResult res = rust_export_dtr_daily_csv(
        fromDateString().toStdString(),
        toDateString().toStdString(),
        search_edit_->text().toStdString(),
        issues_only_chk_->isChecked(),
        target_path.toStdString());
    if (!res.ok) {
        QMessageBox::warning(
            this, "Export Failed", QString::fromStdString(std::string(res.message)));
        return false;
    }
    return true;
}

bool DtrTab::exportRawCsvToPath(const QString& target_path) {
    const ActionResult res = rust_export_dtr_raw_csv(
        fromDateString().toStdString(),
        toDateString().toStdString(),
        search_edit_->text().toStdString(),
        target_path.toStdString());
    if (!res.ok) {
        QMessageBox::warning(
            this, "Export Failed", QString::fromStdString(std::string(res.message)));
        return false;
    }
    return true;
}

void DtrTab::onExportDailyCsv() {
    const QString out = QFileDialog::getSaveFileName(
        this, "Export Daily DTR Summary to CSV", "dtr_daily_summary.csv", "CSV Files (*.csv)");
    if (out.isEmpty()) {
        return;
    }
    if (exportDailyCsvToPath(out)) {
        QMessageBox::information(
            this,
            "DTR Export Complete",
            QString("Saved daily DTR summary to:\n%1").arg(out));
    }
}

void DtrTab::onExportRawCsv() {
    const QString out = QFileDialog::getSaveFileName(
        this, "Export Raw Attendance Punches to CSV", "dtr_raw_punches.csv", "CSV Files (*.csv)");
    if (out.isEmpty()) {
        return;
    }
    if (exportRawCsvToPath(out)) {
        QMessageBox::information(
            this,
            "Raw Punches Export Complete",
            QString("Saved raw attendance punches to:\n%1").arg(out));
    }
}

} // namespace bk100
