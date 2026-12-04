#pragma once

#include "bk100-app/src/bridge.rs.h"
#include "dialogs.h"

#include <QString>
#include <QWidget>

class QLabel;
class QPushButton;
class QStackedWidget;
class QTableWidget;

namespace bk100 {

class ConfigTab : public QWidget {
public:
    explicit ConfigTab(QWidget* parent = nullptr);

    void refreshFromRust();
    void applyTheme(ThemeMode mode);
    bool exportReportToPath(const QString& target_path);

    // Accessors for headless verification and click-through QA.
    const ConfigSnapshot& snapshot() const { return snapshot_; }
    QStackedWidget* mainStack() const { return stack_; }
    QTableWidget* checksTable() const { return table_; }
    QPushButton* exportButton() const { return export_btn_; }
    QPushButton* refreshButton() const { return refresh_btn_; }

private:
    void buildUi();
    void onExportReport();

    ThemeMode theme_ = ThemeMode::Light;
    ConfigSnapshot snapshot_;

    QStackedWidget* stack_ = nullptr;
    QLabel* serial_val_ = nullptr;
    QLabel* backup_val_ = nullptr;
    QLabel* summary_label_ = nullptr;
    QLabel* capacity_label_ = nullptr;
    QLabel* roles_label_ = nullptr;
    QPushButton* refresh_btn_ = nullptr;
    QPushButton* export_btn_ = nullptr;
    QTableWidget* table_ = nullptr;
};

} // namespace bk100
