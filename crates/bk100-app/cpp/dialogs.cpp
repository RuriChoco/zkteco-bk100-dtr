#include "dialogs.h"
#include "bk100-app/src/bridge.rs.h"

#include <QCheckBox>
#include <QComboBox>
#include <QDialogButtonBox>
#include <QFileDialog>
#include <QFormLayout>
#include <QFrame>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QPushButton>
#include <QSpinBox>
#include <QTableWidget>
#include <QVBoxLayout>

namespace bk100 {

QString statusBoxStyle(const QString& severity, ThemeMode theme) {
    if (theme == ThemeMode::Dark) {
        if (severity == "error") {
            return "QLabel { color: #FCA5A5; background-color: #450A0A; border: 1px solid #991B1B; border-radius: 4px; padding: 8px; }";
        }
        if (severity == "warning") {
            return "QLabel { color: #FCD34D; background-color: #451A03; border: 1px solid #92400E; border-radius: 4px; padding: 8px; }";
        }
        return "QLabel { color: #86EFAC; background-color: #052E16; border: 1px solid #166534; border-radius: 4px; padding: 8px; }";
    }
    if (severity == "error") {
        return "QLabel { color: #991B1B; background-color: #FEF2F2; border: 1px solid #FCA5A5; border-radius: 4px; padding: 8px; }";
    }
    if (severity == "warning") {
        return "QLabel { color: #92400E; background-color: #FFFBEB; border: 1px solid #FCD34D; border-radius: 4px; padding: 8px; }";
    }
    return "QLabel { color: #166534; background-color: #F0FDF4; border: 1px solid #86EFAC; border-radius: 4px; padding: 8px; }";
}

EmployeeDialog::EmployeeDialog(
    bool is_edit,
    const EmployeeRow* existing,
    std::uint16_t next_safe_uid,
    const QString& suggested_user_id,
    ThemeMode theme,
    QWidget* parent)
    : QDialog(parent),
      is_edit_(is_edit),
      existing_uid_(existing ? existing->uid : 0),
      theme_(theme) {
    setWindowTitle(is_edit && existing
                       ? QString("Edit Employee (ID %1)").arg(QString::fromStdString(std::string(existing->user_id)))
                       : QString("Add New Employee"));
    setMinimumWidth(480);

    auto* layout = new QVBoxLayout(this);
    layout->setSpacing(10);

    auto* form = new QFormLayout();
    form->setFieldGrowthPolicy(QFormLayout::ExpandingFieldsGrow);

    user_id_edit_ = new QLineEdit(
        existing ? QString::fromStdString(std::string(existing->user_id)) : suggested_user_id);
    user_id_edit_->setPlaceholderText("e.g. 1001 (numeric ID typed on DTR)");
    form->addRow("Employee ID*:", user_id_edit_);

    auto* name_row = new QHBoxLayout();
    name_edit_ = new QLineEdit(
        existing ? QString::fromStdString(std::string(existing->name)) : QString());
    name_edit_->setPlaceholderText("e.g. Juan Dela Cruz (max 23 bytes)");
    name_bytes_label_ = new QLabel("0 / 23 B");
    name_row->addWidget(name_edit_, 1);
    name_row->addWidget(name_bytes_label_);
    form->addRow("Employee Name:", name_row);

    role_combo_ = new QComboBox();
    role_combo_->addItem("Employee", 0);
    role_combo_->addItem("Enroller", 2);
    role_combo_->addItem("Admin", 6);
    role_combo_->addItem("Super Admin", 14);
    if (existing) {
        int idx = role_combo_->findData(static_cast<int>(existing->privilege));
        if (idx < 0) {
            role_combo_->addItem(
                QString::fromStdString(std::string(existing->role_label)),
                static_cast<int>(existing->privilege));
            idx = role_combo_->count() - 1;
        }
        role_combo_->setCurrentIndex(idx);
    }
    form->addRow("Role:", role_combo_);

    password_edit_ = new QLineEdit(
        existing ? QString::fromStdString(std::string(existing->password)) : QString());
    password_edit_->setPlaceholderText("Optional numeric passcode (up to 8 digits)");
    password_edit_->setMaxLength(8);
    form->addRow("Passcode (optional):", password_edit_);

    card_edit_ = new QLineEdit(
        existing && existing->card != 0 ? QString::number(existing->card) : QString());
    card_edit_->setPlaceholderText("Optional RFID card number");
    form->addRow("RFID Card # (optional):", card_edit_);

    group_spin_ = new QSpinBox();
    group_spin_->setRange(1, 99);
    group_spin_->setValue(existing ? existing->group : 1);
    form->addRow("Access Group:", group_spin_);

    auto* uid_row = new QHBoxLayout();
    uid_spin_ = new QSpinBox();
    uid_spin_->setRange(1, 65535);
    uid_spin_->setValue(existing ? existing->uid : next_safe_uid);
    uid_spin_->setEnabled(false);
    uid_row->addWidget(uid_spin_);

    if (is_edit) {
        auto* lock_lbl = new QLabel("Locked to protect saved fingerprints and face");
        uid_row->addWidget(lock_lbl, 1);
    } else {
        manual_uid_chk_ = new QCheckBox("Manual slot");
        QObject::connect(manual_uid_chk_, &QCheckBox::toggled, uid_spin_, &QSpinBox::setEnabled);
        auto* auto_lbl = new QLabel("Auto-assigned next safe slot");
        uid_row->addWidget(manual_uid_chk_);
        uid_row->addWidget(auto_lbl, 1);
    }
    form->addRow("Internal Slot (IT):", uid_row);

    layout->addLayout(form);

    validation_label_ = new QLabel();
    validation_label_->setWordWrap(true);
    layout->addWidget(validation_label_);

    buttons_ = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    buttons_->button(QDialogButtonBox::Ok)->setText(is_edit ? "Save Changes" : "Add Employee");
    QObject::connect(buttons_, &QDialogButtonBox::accepted, this, [this]() { handleAccept(); });
    QObject::connect(buttons_, &QDialogButtonBox::rejected, this, &QDialog::reject);
    layout->addWidget(buttons_);

    QObject::connect(uid_spin_, &QSpinBox::valueChanged, this, [this](int) { runValidation(); });
    QObject::connect(user_id_edit_, &QLineEdit::textChanged, this, [this](const QString&) { runValidation(); });
    QObject::connect(name_edit_, &QLineEdit::textChanged, this, [this](const QString&) { runValidation(); });
    QObject::connect(password_edit_, &QLineEdit::textChanged, this, [this](const QString&) { runValidation(); });
    QObject::connect(card_edit_, &QLineEdit::textChanged, this, [this](const QString&) { runValidation(); });

    runValidation();
    if (is_edit) {
        name_edit_->setFocus();
        name_edit_->selectAll();
    } else {
        user_id_edit_->setFocus();
        user_id_edit_->selectAll();
    }
}

std::uint16_t EmployeeDialog::selectedUid() const {
    return static_cast<std::uint16_t>(uid_spin_->value());
}

QString EmployeeDialog::userId() const {
    return user_id_edit_->text().trimmed();
}

QString EmployeeDialog::employeeName() const {
    return name_edit_->text().trimmed();
}

std::uint8_t EmployeeDialog::privilege() const {
    return static_cast<std::uint8_t>(role_combo_->currentData().toInt());
}

QString EmployeeDialog::password() const {
    return password_edit_->text().trimmed();
}

QString EmployeeDialog::cardNumber() const {
    return card_edit_->text().trimmed();
}

std::uint8_t EmployeeDialog::accessGroup() const {
    return static_cast<std::uint8_t>(group_spin_->value());
}

QPushButton* EmployeeDialog::okButton() const {
    return buttons_->button(QDialogButtonBox::Ok);
}

QString EmployeeDialog::validationText() const {
    return validation_label_->text();
}

void EmployeeDialog::runValidation() {
    const QByteArray name_utf8 = employeeName().toUtf8();
    name_bytes_label_->setText(QString("%1 / 23 B").arg(name_utf8.size()));

    const std::string uid_str = userId().toStdString();
    const std::string name_str = employeeName().toStdString();
    const std::string pwd_str = password().toStdString();
    const std::string card_str = cardNumber().toStdString();

    const DraftValidationResult res = rust_validate_draft(
        is_edit_,
        existing_uid_,
        selectedUid(),
        uid_str,
        name_str,
        privilege(),
        pwd_str,
        card_str,
        accessGroup());

    validation_label_->setText(QString::fromStdString(std::string(res.summary)));
    if (res.has_errors) {
        validation_label_->setStyleSheet(statusBoxStyle("error", theme_));
    } else if (res.has_warnings) {
        validation_label_->setStyleSheet(statusBoxStyle("warning", theme_));
    } else {
        validation_label_->setStyleSheet(statusBoxStyle("pass", theme_));
    }
    buttons_->button(QDialogButtonBox::Ok)->setEnabled(!res.has_errors);
}

void EmployeeDialog::handleAccept() {
    runValidation();
    if (buttons_->button(QDialogButtonBox::Ok)->isEnabled()) {
        accept();
    }
}

UsbSelectDialog::UsbSelectDialog(const QString& current_folder, QWidget* parent)
    : QDialog(parent), current_folder_(current_folder) {
    setWindowTitle("Select BK100 Pro USB Drive or Folder");
    setMinimumSize(520, 340);

    auto* layout = new QVBoxLayout(this);
    layout->setSpacing(10);

    info_label_ = new QLabel(
        "Detected removable USB drives appear below. Plug in your FAT32 DTR flash drive, "
        "click Refresh Drives, or choose a folder manually.");
    info_label_->setWordWrap(true);
    layout->addWidget(info_label_);

    drive_list_ = new QListWidget();
    drive_list_->setAlternatingRowColors(true);
    QObject::connect(drive_list_, &QListWidget::itemDoubleClicked, this, [this](QListWidgetItem*) {
        acceptSelectedDrive();
    });
    QObject::connect(drive_list_, &QListWidget::currentRowChanged, this, [this](int row) {
        open_drive_btn_->setEnabled(row >= 0 && drive_list_->item(row)->data(Qt::UserRole).isValid());
    });
    layout->addWidget(drive_list_, 1);

    auto* btn_row = new QHBoxLayout();
    auto* refresh_btn = new QPushButton("Refresh Drives");
    refresh_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(refresh_btn, &QPushButton::clicked, this, [this]() { refreshDrives(); });

    auto* browse_btn = new QPushButton("Choose Folder...");
    browse_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(browse_btn, &QPushButton::clicked, this, [this]() { chooseManualFolder(); });

    open_drive_btn_ = new QPushButton("Open Selected Drive");
    open_drive_btn_->setCursor(Qt::PointingHandCursor);
    open_drive_btn_->setObjectName("primaryButton");
    QObject::connect(open_drive_btn_, &QPushButton::clicked, this, [this]() { acceptSelectedDrive(); });

    auto* cancel_btn = new QPushButton("Cancel");
    cancel_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(cancel_btn, &QPushButton::clicked, this, &QDialog::reject);

    btn_row->addWidget(refresh_btn);
    btn_row->addWidget(browse_btn);
    btn_row->addStretch(1);
    btn_row->addWidget(cancel_btn);
    btn_row->addWidget(open_drive_btn_);
    layout->addLayout(btn_row);

    refreshDrives();
}

void UsbSelectDialog::refreshDrives() {
    drive_list_->clear();
    const auto drives = rust_detect_usb_drives();
    if (drives.empty()) {
        auto* item = new QListWidgetItem(
            "No removable USB drives detected. Insert a FAT32 drive or click Choose Folder...");
        item->setFlags(Qt::NoItemFlags);
        drive_list_->addItem(item);
        open_drive_btn_->setEnabled(false);
        return;
    }

    for (const auto& d : drives) {
        const QString fs_label = d.fs_type.empty()
                                     ? QString("Unknown FS")
                                     : QString::fromStdString(std::string(d.fs_type)).toUpper();
        const QString user_note = d.has_user_dat ? "user.dat found" : "No user.dat yet";
        const QString fat_note = d.is_fat32 ? "" : " [Non-FAT32 warning]";
        const QString text = QString("%1  (%2, %3)%4  -  %5")
                                 .arg(QString::fromStdString(std::string(d.label)))
                                 .arg(fs_label)
                                 .arg(user_note)
                                 .arg(fat_note)
                                 .arg(QString::fromStdString(std::string(d.path)));
        auto* item = new QListWidgetItem(text);
        item->setData(Qt::UserRole, QString::fromStdString(std::string(d.path)));
        drive_list_->addItem(item);
    }
    drive_list_->setCurrentRow(0);
    open_drive_btn_->setEnabled(true);
}

void UsbSelectDialog::chooseManualFolder() {
    const QString chosen = QFileDialog::getExistingDirectory(
        this,
        "Select BK100 Pro USB Root or Backup Folder",
        current_folder_);
    if (!chosen.isEmpty()) {
        selected_folder_ = chosen;
        accept();
    }
}

void UsbSelectDialog::acceptSelectedDrive() {
    QListWidgetItem* item = drive_list_->currentItem();
    if (!item) {
        return;
    }
    const QVariant v = item->data(Qt::UserRole);
    if (!v.isValid()) {
        return;
    }
    selected_folder_ = v.toString();
    accept();
}

CsvImportDialog::CsvImportDialog(
    const CsvPreviewResult& preview,
    ThemeMode theme,
    QWidget* parent)
    : QDialog(parent) {
    setWindowTitle("Preview CSV Employee Import");
    setMinimumSize(720, 440);

    auto* layout = new QVBoxLayout(this);
    layout->setSpacing(10);

    QString summary = QString("Ready to review: %1 to add, %2 to update, %3 row error(s).")
                          .arg(preview.added_count)
                          .arg(preview.updated_count)
                          .arg(preview.error_count);
    if (preview.used_latin1_fallback) {
        summary += " Note: Decoded non-UTF-8 file using Latin-1 fallback.";
    }
    auto* summary_lbl = new QLabel(summary);
    summary_lbl->setWordWrap(true);
    layout->addWidget(summary_lbl);

    if (preview.has_blocking_conflicts && !preview.conflict_summary.empty()) {
        auto* err_lbl = new QLabel(
            QString("Blocking conflicts found:\n%1")
                .arg(QString::fromStdString(std::string(preview.conflict_summary))));
        err_lbl->setWordWrap(true);
        err_lbl->setStyleSheet(statusBoxStyle("error", theme));
        layout->addWidget(err_lbl);
    }

    auto* table = new QTableWidget(static_cast<int>(preview.rows.size()), 6, this);
    table->setHorizontalHeaderLabels({"CSV Row", "Action", "Employee ID", "Employee Name", "Role", "Details"});
    table->setEditTriggers(QAbstractItemView::NoEditTriggers);
    table->setSelectionBehavior(QAbstractItemView::SelectRows);
    table->setAlternatingRowColors(true);
    table->verticalHeader()->setVisible(false);
    table->horizontalHeader()->setSectionResizeMode(QHeaderView::ResizeToContents);
    table->horizontalHeader()->setSectionResizeMode(5, QHeaderView::Stretch);

    for (int i = 0; i < static_cast<int>(preview.rows.size()); ++i) {
        const auto& r = preview.rows[static_cast<size_t>(i)];
        table->setItem(i, 0, new QTableWidgetItem(QString::number(r.row_number)));
        table->setItem(i, 1, new QTableWidgetItem(QString::fromStdString(std::string(r.action))));
        table->setItem(i, 2, new QTableWidgetItem(QString::fromStdString(std::string(r.user_id))));
        table->setItem(i, 3, new QTableWidgetItem(QString::fromStdString(std::string(r.name))));
        table->setItem(i, 4, new QTableWidgetItem(QString::fromStdString(std::string(r.role_label))));
        table->setItem(i, 5, new QTableWidgetItem(QString::fromStdString(std::string(r.message))));
    }
    layout->addWidget(table, 1);

    auto* buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    auto* ok_btn = buttons->button(QDialogButtonBox::Ok);
    ok_btn->setObjectName("primaryButton");
    ok_btn->setText("Import Employees");
    const bool can_import =
        preview.error_count == 0 && !preview.has_blocking_conflicts &&
        (preview.added_count + preview.updated_count > 0);
    ok_btn->setEnabled(can_import);

    QObject::connect(buttons, &QDialogButtonBox::accepted, this, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, this, &QDialog::reject);
    layout->addWidget(buttons);
}

QPushButton* CsvImportDialog::importButton() const {
    if (auto* box = findChild<QDialogButtonBox*>()) {
        return box->button(QDialogButtonBox::Ok);
    }
    return nullptr;
}

} // namespace bk100
