#pragma once

#include "bk100-app/src/bridge.rs.h"
#include "config_tab.h"
#include "dialogs.h"
#include "dtr_tab.h"

#include <QMainWindow>
#include <QString>
#include <vector>

class QAction;
class QCloseEvent;
class QLabel;
class QLineEdit;
class QListWidget;
class QPlainTextEdit;
class QPushButton;
class QStackedWidget;
class QTabWidget;
class QTableWidget;
class QWidget;

namespace bk100 {

class MainWindow : public QMainWindow {
public:
    explicit MainWindow(const QString& initial_folder, QWidget* parent = nullptr);

    void loadFolderPath(const QString& folder, bool confirm_discard = true);
    void clearToEmptyState();
    void applyTheme(ThemeMode mode);
    ThemeMode themeMode() const { return theme_; }

    // Accessors for headless verification and click-through QA.
    const SessionSnapshot& snapshot() const { return snapshot_; }
    QPushButton* selectUsbButton() const { return select_usb_btn_; }
    QPushButton* refreshButton() const { return refresh_btn_; }
    QPushButton* addButton() const { return add_btn_; }
    QPushButton* editButton() const { return edit_btn_; }
    QPushButton* removeButton() const { return remove_btn_; }
    QPushButton* undoButton() const { return undo_btn_; }
    QPushButton* importCsvButton() const { return import_csv_btn_; }
    QPushButton* exportCsvButton() const { return export_csv_btn_; }
    QPushButton* saveUsbButton() const { return save_usb_btn_; }
    QPushButton* techToggleButton() const { return tech_toggle_btn_; }
    QLineEdit* searchEdit() const { return search_edit_; }
    QTableWidget* employeeTable() const { return table_; }
    QStackedWidget* mainStack() const { return stack_; }
    QTabWidget* mainTabs() const { return main_tabs_; }
    DtrTab* dtrTab() const { return dtr_tab_; }
    ConfigTab* configTab() const { return config_tab_; }
    QWidget* techDrawer() const { return tech_drawer_; }
    QTabWidget* techTabs() const { return tech_tabs_; }

    void setTechDetailsExpanded(bool expanded);
    void filterEmployees(const QString& query);
    bool selectRowByUid(std::uint16_t uid);
    int visibleRowCount() const;

protected:
    void closeEvent(QCloseEvent* event) override;

private:
    void buildMenus();
    void buildUi();
    bool confirmDiscardIfDirty();
    void refreshFromRust(std::uint16_t select_uid = 0);
    void updateWindowTitle();
    void updateInspectorForSelectedRow();
    std::uint16_t selectedUid() const;
    const EmployeeRow* findEmployeeByUid(std::uint16_t uid) const;

    void onSelectUsbDrive();
    void onRefresh();
    void onAddEmployee();
    void onEditSelected();
    void onRemoveSelected();
    void onUndo();
    void onImportCsv();
    void onExportCsv();
    void onSaveToUsb(bool choose_another_folder);
    void onJumpToFirstProblem();

    SessionSnapshot snapshot_;
    ThemeMode theme_ = ThemeMode::Light;

    QTabWidget* main_tabs_ = nullptr;
    DtrTab* dtr_tab_ = nullptr;
    ConfigTab* config_tab_ = nullptr;

    QLineEdit* folder_edit_ = nullptr;
    QLabel* summary_label_ = nullptr;
    QPushButton* select_usb_btn_ = nullptr;
    QPushButton* refresh_btn_ = nullptr;

    QPushButton* add_btn_ = nullptr;
    QPushButton* edit_btn_ = nullptr;
    QPushButton* remove_btn_ = nullptr;
    QPushButton* undo_btn_ = nullptr;
    QPushButton* import_csv_btn_ = nullptr;
    QPushButton* export_csv_btn_ = nullptr;
    QLineEdit* search_edit_ = nullptr;
    QPushButton* save_usb_btn_ = nullptr;

    QPushButton* problem_banner_btn_ = nullptr;

    QStackedWidget* stack_ = nullptr;
    QTableWidget* table_ = nullptr;
    QLabel* loading_label_ = nullptr;
    QLabel* error_detail_label_ = nullptr;

    QPushButton* tech_toggle_btn_ = nullptr;
    QWidget* tech_drawer_ = nullptr;
    QTabWidget* tech_tabs_ = nullptr;
    QLabel* insp_uid_ = nullptr;
    QLabel* insp_user_id_ = nullptr;
    QLabel* insp_name_ = nullptr;
    QLabel* insp_role_ = nullptr;
    QLabel* insp_pwd_ = nullptr;
    QLabel* insp_card_ = nullptr;
    QLabel* insp_group_ = nullptr;
    QLabel* insp_bio_ = nullptr;
    QPlainTextEdit* hex_view_ = nullptr;
    QLabel* sys_meta_label_ = nullptr;
    QListWidget* checks_list_ = nullptr;

    QAction* save_action_ = nullptr;
    QAction* save_copy_action_ = nullptr;
    QAction* export_csv_action_ = nullptr;
    QAction* import_csv_action_ = nullptr;
    QAction* undo_action_ = nullptr;
    QAction* edit_action_ = nullptr;
    QAction* remove_action_ = nullptr;
    QAction* light_theme_action_ = nullptr;
    QAction* dark_theme_action_ = nullptr;
};

} // namespace bk100
