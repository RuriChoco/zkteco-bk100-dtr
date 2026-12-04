#include "config_tab.h"

#include <QFileDialog>
#include <QFont>
#include <QFrame>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QLabel>
#include <QMessageBox>
#include <QPushButton>
#include <QStackedWidget>
#include <QTableWidget>
#include <QVBoxLayout>

namespace bk100 {

namespace {

QLabel* makeTransparentLabel(const QString& text = QString()) {
    auto* lbl = new QLabel(text);
    lbl->setStyleSheet("QLabel { background-color: transparent; }");
    return lbl;
}

} // namespace

ConfigTab::ConfigTab(QWidget* parent)
    : QWidget(parent) {
    buildUi();
    refreshFromRust();
}

void ConfigTab::buildUi() {
    auto* root = new QVBoxLayout(this);
    root->setContentsMargins(0, 8, 0, 0);
    root->setSpacing(10);

    stack_ = new QStackedWidget();

    // Page 0: Loaded device configuration checks
    auto* loaded_page = new QWidget();
    auto* loaded_vbox = new QVBoxLayout(loaded_page);
    loaded_vbox->setContentsMargins(0, 0, 0, 0);
    loaded_vbox->setSpacing(10);

    // Top identity & health header card
    auto* header_panel = new QFrame();
    header_panel->setObjectName("surfacePanel");
    auto* header_hbox = new QHBoxLayout(header_panel);
    header_hbox->setContentsMargins(12, 10, 12, 10);
    header_hbox->setSpacing(12);

    auto* meta_grid = new QGridLayout();
    meta_grid->setHorizontalSpacing(14);
    meta_grid->setVerticalSpacing(4);

    auto* serial_cap = makeTransparentLabel("Device Serial:");
    QFont bold_font = serial_cap->font();
    bold_font.setWeight(QFont::Medium);
    serial_cap->setFont(bold_font);
    serial_val_ = makeTransparentLabel("-");
    serial_val_->setTextInteractionFlags(Qt::TextSelectableByMouse);

    auto* backup_cap = makeTransparentLabel("Last Full Backup:");
    backup_cap->setFont(bold_font);
    backup_val_ = makeTransparentLabel("-");
    backup_val_->setTextInteractionFlags(Qt::TextSelectableByMouse);

    summary_label_ = makeTransparentLabel("No USB drive loaded");
    QFont caption_font = summary_label_->font();
    caption_font.setPointSize(std::max(9, caption_font.pointSize() - 1));
    summary_label_->setFont(caption_font);

    meta_grid->addWidget(serial_cap, 0, 0);
    meta_grid->addWidget(serial_val_, 0, 1);
    meta_grid->addWidget(backup_cap, 0, 2);
    meta_grid->addWidget(backup_val_, 0, 3);
    meta_grid->addWidget(summary_label_, 1, 0, 1, 4);
    meta_grid->setColumnStretch(3, 1);

    refresh_btn_ = new QPushButton("Refresh Checks");
    refresh_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(refresh_btn_, &QPushButton::clicked, this, [this]() { refreshFromRust(); });

    export_btn_ = new QPushButton("Export Diagnostic Report...");
    export_btn_->setObjectName("primaryButton");
    export_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(export_btn_, &QPushButton::clicked, this, [this]() { onExportReport(); });

    header_hbox->addLayout(meta_grid, 1);
    header_hbox->addWidget(refresh_btn_);
    header_hbox->addWidget(export_btn_);
    loaded_vbox->addWidget(header_panel);

    // Middle two-column summary row
    auto* cards_row = new QHBoxLayout();
    cards_row->setSpacing(10);

    auto* cap_card = new QFrame();
    cap_card->setObjectName("surfacePanel");
    auto* cap_vbox = new QVBoxLayout(cap_card);
    cap_vbox->setContentsMargins(12, 10, 12, 10);
    cap_vbox->setSpacing(6);
    auto* cap_title = makeTransparentLabel("Device Capacity (BK100 Pro Limits)");
    cap_title->setFont(bold_font);
    capacity_label_ = makeTransparentLabel("-");
    capacity_label_->setWordWrap(true);
    capacity_label_->setTextInteractionFlags(Qt::TextSelectableByMouse);
    cap_vbox->addWidget(cap_title);
    cap_vbox->addWidget(capacity_label_, 1);

    auto* roles_card = new QFrame();
    roles_card->setObjectName("surfacePanel");
    auto* roles_vbox = new QVBoxLayout(roles_card);
    roles_vbox->setContentsMargins(12, 10, 12, 10);
    roles_vbox->setSpacing(6);
    auto* roles_title = makeTransparentLabel("Account Roles and Schedules");
    roles_title->setFont(bold_font);
    roles_label_ = makeTransparentLabel("-");
    roles_label_->setWordWrap(true);
    roles_label_->setTextInteractionFlags(Qt::TextSelectableByMouse);
    roles_vbox->addWidget(roles_title);
    roles_vbox->addWidget(roles_label_, 1);

    cards_row->addWidget(cap_card, 1);
    cards_row->addWidget(roles_card, 1);
    loaded_vbox->addLayout(cards_row);

    // Bottom configuration checklist table
    table_ = new QTableWidget(0, 3);
    table_->setHorizontalHeaderLabels({"Status", "Check", "Details"});
    table_->setSelectionBehavior(QAbstractItemView::SelectRows);
    table_->setSelectionMode(QAbstractItemView::SingleSelection);
    table_->setEditTriggers(QAbstractItemView::NoEditTriggers);
    table_->setAlternatingRowColors(true);
    table_->setWordWrap(true);
    table_->verticalHeader()->setVisible(false);
    table_->horizontalHeader()->setSectionResizeMode(QHeaderView::ResizeToContents);
    table_->horizontalHeader()->setSectionResizeMode(2, QHeaderView::Stretch);
    table_->setAccessibleName("Device configuration health checks");
    loaded_vbox->addWidget(table_, 1);

    stack_->addWidget(loaded_page);

    // Page 1: Empty state
    auto* empty_page = new QFrame();
    empty_page->setObjectName("surfacePanel");
    auto* empty_vbox = new QVBoxLayout(empty_page);
    empty_vbox->setAlignment(Qt::AlignCenter);
    empty_vbox->setSpacing(10);
    auto* empty_title = makeTransparentLabel("No USB drive loaded");
    QFont h_font = empty_title->font();
    h_font.setPointSize(14);
    h_font.setWeight(QFont::Medium);
    empty_title->setFont(h_font);
    empty_title->setAlignment(Qt::AlignCenter);
    auto* empty_desc = makeTransparentLabel(
        "Select a BK100 Pro USB drive above to inspect device settings and health.");
    empty_desc->setAlignment(Qt::AlignCenter);
    empty_desc->setWordWrap(true);
    empty_vbox->addWidget(empty_title);
    empty_vbox->addWidget(empty_desc);
    stack_->addWidget(empty_page);

    root->addWidget(stack_, 1);
}

void ConfigTab::refreshFromRust() {
    snapshot_ = rust_get_config_snapshot();
    const QString view = QString::fromStdString(std::string(snapshot_.view_state));
    if (view != "loaded") {
        stack_->setCurrentIndex(1);
        return;
    }

    stack_->setCurrentIndex(0);
    serial_val_->setText(QString::fromStdString(std::string(snapshot_.device_serial)));
    backup_val_->setText(QString::fromStdString(std::string(snapshot_.backup_status)));
    summary_label_->setText(QString::fromStdString(std::string(snapshot_.summary_text)));

    QStringList cap_lines;
    for (const auto& l : snapshot_.capacity_lines) {
        cap_lines << QString::fromStdString(std::string(l));
    }
    capacity_label_->setText(cap_lines.join("\n"));

    QStringList role_lines;
    for (const auto& l : snapshot_.role_lines) {
        role_lines << QString::fromStdString(std::string(l));
    }
    roles_label_->setText(role_lines.join("\n"));

    table_->setRowCount(static_cast<int>(snapshot_.checks.size()));
    for (int r = 0; r < static_cast<int>(snapshot_.checks.size()); ++r) {
        const auto& item = snapshot_.checks[static_cast<size_t>(r)];
        const QString sev = QString::fromStdString(std::string(item.severity));
        QString status_tag = "[Pass]";
        if (sev == "error") {
            status_tag = "[Error]";
        } else if (sev == "warning") {
            status_tag = "[Warning]";
        }
        table_->setItem(r, 0, new QTableWidgetItem(status_tag));
        table_->setItem(r, 1, new QTableWidgetItem(QString::fromStdString(std::string(item.title))));
        table_->setItem(r, 2, new QTableWidgetItem(QString::fromStdString(std::string(item.detail))));
    }
    table_->resizeRowsToContents();
}

void ConfigTab::applyTheme(ThemeMode mode) {
    theme_ = mode;
}

bool ConfigTab::exportReportToPath(const QString& target_path) {
    const ActionResult res = rust_export_diagnostic_report(target_path.toStdString());
    if (!res.ok) {
        QMessageBox::warning(
            this, "Export Failed", QString::fromStdString(std::string(res.message)));
        return false;
    }
    return true;
}

void ConfigTab::onExportReport() {
    const QString out = QFileDialog::getSaveFileName(
        this,
        "Save Device Diagnostic Summary",
        "bk100_diagnostic_report.txt",
        "Text Files (*.txt);;All Files (*)");
    if (out.isEmpty()) {
        return;
    }
    if (exportReportToPath(out)) {
        QMessageBox::information(
            this,
            "Diagnostic Report Saved",
            QString("Saved device diagnostic summary to:\n%1").arg(out));
    }
}

} // namespace bk100
