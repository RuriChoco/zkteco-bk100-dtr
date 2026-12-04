#pragma once

#include <QDialog>
#include <QString>
#include <cstdint>

class QCheckBox;
class QComboBox;
class QDialogButtonBox;
class QLabel;
class QLineEdit;
class QListWidget;
class QPushButton;
class QSpinBox;
class QTableWidget;

namespace bk100 {

struct CsvPreviewResult;
struct EmployeeRow;

enum class ThemeMode {
    Light,
    Dark,
};

QString statusBoxStyle(const QString& severity, ThemeMode theme);

class EmployeeDialog : public QDialog {
public:
    EmployeeDialog(
        bool is_edit,
        const EmployeeRow* existing,
        std::uint16_t next_safe_uid,
        const QString& suggested_user_id,
        ThemeMode theme,
        QWidget* parent = nullptr);

    std::uint16_t selectedUid() const;
    QString userId() const;
    QString employeeName() const;
    std::uint8_t privilege() const;
    QString password() const;
    QString cardNumber() const;
    std::uint8_t accessGroup() const;

    // Exposed for automated UI verification.
    QLineEdit* userIdEdit() const { return user_id_edit_; }
    QLineEdit* nameEdit() const { return name_edit_; }
    QLineEdit* passwordEdit() const { return password_edit_; }
    QPushButton* okButton() const;
    QString validationText() const;

private:
    void runValidation();
    void handleAccept();

    bool is_edit_;
    std::uint16_t existing_uid_;
    ThemeMode theme_;

    QSpinBox* uid_spin_ = nullptr;
    QCheckBox* manual_uid_chk_ = nullptr;
    QLineEdit* user_id_edit_ = nullptr;
    QLineEdit* name_edit_ = nullptr;
    QLabel* name_bytes_label_ = nullptr;
    QComboBox* role_combo_ = nullptr;
    QLineEdit* password_edit_ = nullptr;
    QLineEdit* card_edit_ = nullptr;
    QSpinBox* group_spin_ = nullptr;
    QLabel* validation_label_ = nullptr;
    QDialogButtonBox* buttons_ = nullptr;
};

class UsbSelectDialog : public QDialog {
public:
    explicit UsbSelectDialog(const QString& current_folder, QWidget* parent = nullptr);

    QString selectedFolder() const { return selected_folder_; }

    void refreshDrives();

private:
    void chooseManualFolder();
    void acceptSelectedDrive();

    QString current_folder_;
    QString selected_folder_;
    QListWidget* drive_list_ = nullptr;
    QLabel* info_label_ = nullptr;
    QPushButton* open_drive_btn_ = nullptr;
};

class CsvImportDialog : public QDialog {
public:
    CsvImportDialog(const CsvPreviewResult& preview, ThemeMode theme, QWidget* parent = nullptr);

    QPushButton* importButton() const;
};

} // namespace bk100
