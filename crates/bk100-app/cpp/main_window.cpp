#include "main_window.h"

#include <QAction>
#include <QActionGroup>
#include <QApplication>
#include <QCloseEvent>
#include <QFileDialog>
#include <QFont>
#include <QFontDatabase>
#include <QFrame>
#include <QGridLayout>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QKeySequence>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QPalette>
#include <QPlainTextEdit>
#include <QPushButton>
#include <QStackedWidget>
#include <QStatusBar>
#include <QTabWidget>
#include <QTableWidget>
#include <QVBoxLayout>

namespace bk100 {

namespace {

QString buildAppStyleSheet(ThemeMode mode) {
    if (mode == ThemeMode::Dark) {
        return R"(
            QMainWindow, QDialog, QWidget {
                background-color: #111827;
                color: #F9FAFB;
            }
            QMenuBar, QMenu {
                background-color: #1F2937;
                color: #F9FAFB;
                border-bottom: 1px solid #374151;
            }
            QMenu::item:selected {
                background-color: #2563EB;
                color: #FFFFFF;
            }
            QLineEdit, QSpinBox, QComboBox, QPlainTextEdit, QListWidget, QTableWidget {
                background-color: #1F2937;
                color: #F9FAFB;
                border: 1px solid #4B5563;
                border-radius: 4px;
                padding: 4px 6px;
            }
            QHeaderView::section {
                background-color: #1F2937;
                color: #D1D5DB;
                border: 1px solid #374151;
                padding: 5px 8px;
                font-weight: 500;
            }
            QTableWidget::item:selected {
                background-color: #2563EB;
                color: #FFFFFF;
            }
            QPushButton {
                background-color: #1F2937;
                color: #F9FAFB;
                border: 1px solid #4B5563;
                border-radius: 4px;
                padding: 6px 12px;
            }
            QPushButton:hover {
                background-color: #374151;
            }
            QPushButton:disabled {
                color: #6B7280;
                background-color: #111827;
                border-color: #374151;
            }
            QPushButton#primaryButton {
                background-color: #2563EB;
                color: #FFFFFF;
                border: 1px solid #60A5FA;
                font-weight: 600;
            }
            QPushButton#primaryButton:hover {
                background-color: #1D4ED8;
            }
            QPushButton#primaryButton:disabled {
                background-color: #1E3A8A;
                color: #9CA3AF;
                border-color: #374151;
            }
            QPushButton:focus, QLineEdit:focus, QSpinBox:focus, QComboBox:focus,
            QTableWidget:focus, QListWidget:focus, QPlainTextEdit:focus, QCheckBox:focus {
                border: 2px solid #60A5FA;
            }
            QStatusBar {
                background-color: #1F2937;
                color: #D1D5DB;
                border-top: 1px solid #374151;
            }
            QFrame#surfacePanel {
                background-color: #1F2937;
                border: 1px solid #374151;
                border-radius: 6px;
            }
            QTabWidget::pane {
                border: 1px solid #374151;
                border-radius: 4px;
            }
            QTabBar::tab {
                background-color: #1F2937;
                color: #D1D5DB;
                padding: 6px 12px;
                border: 1px solid #374151;
                border-top-left-radius: 4px;
                border-top-right-radius: 4px;
            }
            QTabBar::tab:selected {
                background-color: #111827;
                color: #F9FAFB;
                border-bottom: 2px solid #60A5FA;
            }
        )";
    }

    return R"(
        QMainWindow, QDialog, QWidget {
            background-color: #FFFFFF;
            color: #111827;
        }
        QMenuBar, QMenu {
            background-color: #F8FAFC;
            color: #111827;
            border-bottom: 1px solid #E2E8F0;
        }
        QMenu::item:selected {
            background-color: #1D4ED8;
            color: #FFFFFF;
        }
        QLineEdit, QSpinBox, QComboBox, QPlainTextEdit, QListWidget, QTableWidget {
            background-color: #FFFFFF;
            color: #111827;
            border: 1px solid #CBD5E1;
            border-radius: 4px;
            padding: 4px 6px;
        }
        QHeaderView::section {
            background-color: #F8FAFC;
            color: #374151;
            border: 1px solid #E2E8F0;
            padding: 5px 8px;
            font-weight: 500;
        }
        QTableWidget::item:selected {
            background-color: #1D4ED8;
            color: #FFFFFF;
        }
        QPushButton {
            background-color: #F8FAFC;
            color: #111827;
            border: 1px solid #CBD5E1;
            border-radius: 4px;
            padding: 6px 12px;
        }
        QPushButton:hover {
            background-color: #E2E8F0;
        }
        QPushButton:disabled {
            color: #6B7280;
            background-color: #F1F5F9;
            border-color: #E2E8F0;
        }
        QPushButton#primaryButton {
            background-color: #1D4ED8;
            color: #FFFFFF;
            border: 1px solid #1E3A8A;
            font-weight: 600;
        }
        QPushButton#primaryButton:hover {
            background-color: #1E40AF;
        }
        QPushButton#primaryButton:disabled {
            background-color: #93C5FD;
            color: #1E3A8A;
            border-color: #93C5FD;
        }
        QPushButton:focus, QLineEdit:focus, QSpinBox:focus, QComboBox:focus,
        QTableWidget:focus, QListWidget:focus, QPlainTextEdit:focus, QCheckBox:focus {
            border: 2px solid #1D4ED8;
        }
        QStatusBar {
            background-color: #F8FAFC;
            color: #4B5563;
            border-top: 1px solid #E2E8F0;
        }
        QFrame#surfacePanel {
            background-color: #F8FAFC;
            border: 1px solid #E2E8F0;
            border-radius: 6px;
        }
        QTabWidget::pane {
            border: 1px solid #CBD5E1;
            border-radius: 4px;
        }
        QTabBar::tab {
            background-color: #F8FAFC;
            color: #374151;
            padding: 6px 12px;
            border: 1px solid #CBD5E1;
            border-top-left-radius: 4px;
            border-top-right-radius: 4px;
        }
        QTabBar::tab:selected {
            background-color: #FFFFFF;
            color: #111827;
            border-bottom: 2px solid #1D4ED8;
        }
    )";
}

} // namespace

MainWindow::MainWindow(const QString& initial_folder, QWidget* parent)
    : QMainWindow(parent) {
    resize(1024, 680);
    setMinimumSize(780, 520);

    buildMenus();
    buildUi();
    applyTheme(ThemeMode::Light);

    if (initial_folder.trimmed().isEmpty()) {
        clearToEmptyState();
    } else {
        loadFolderPath(initial_folder, false);
    }
}

void MainWindow::buildMenus() {
    auto* file_menu = menuBar()->addMenu("&File");

    auto* open_act = new QAction("&Select USB Drive...", this);
    open_act->setShortcut(QKeySequence::Open);
    QObject::connect(open_act, &QAction::triggered, this, [this]() { onSelectUsbDrive(); });
    file_menu->addAction(open_act);

    auto* refresh_act = new QAction("&Refresh", this);
    refresh_act->setShortcuts({QKeySequence::Refresh, QKeySequence(Qt::Key_F5)});
    QObject::connect(refresh_act, &QAction::triggered, this, [this]() { onRefresh(); });
    file_menu->addAction(refresh_act);

    file_menu->addSeparator();

    import_csv_action_ = new QAction("&Import CSV...", this);
    QObject::connect(import_csv_action_, &QAction::triggered, this, [this]() { onImportCsv(); });
    file_menu->addAction(import_csv_action_);

    export_csv_action_ = new QAction("&Export CSV...", this);
    QObject::connect(export_csv_action_, &QAction::triggered, this, [this]() { onExportCsv(); });
    file_menu->addAction(export_csv_action_);

    file_menu->addSeparator();

    save_action_ = new QAction("&Save to USB Drive", this);
    save_action_->setShortcut(QKeySequence::Save);
    QObject::connect(save_action_, &QAction::triggered, this, [this]() { onSaveToUsb(false); });
    file_menu->addAction(save_action_);

    save_copy_action_ = new QAction("Save Copy to &Another Folder...", this);
    save_copy_action_->setShortcut(QKeySequence("Ctrl+Shift+S"));
    QObject::connect(save_copy_action_, &QAction::triggered, this, [this]() { onSaveToUsb(true); });
    file_menu->addAction(save_copy_action_);

    file_menu->addSeparator();

    auto* quit_act = new QAction("&Quit", this);
    quit_act->setShortcut(QKeySequence::Quit);
    QObject::connect(quit_act, &QAction::triggered, this, &QWidget::close);
    file_menu->addAction(quit_act);

    auto* emp_menu = menuBar()->addMenu("&Employees");

    auto* add_act = new QAction("&Add Employee...", this);
    add_act->setShortcut(QKeySequence::New);
    QObject::connect(add_act, &QAction::triggered, this, [this]() { onAddEmployee(); });
    emp_menu->addAction(add_act);

    edit_action_ = new QAction("&Edit Selected...", this);
    edit_action_->setShortcut(QKeySequence("Ctrl+E"));
    QObject::connect(edit_action_, &QAction::triggered, this, [this]() { onEditSelected(); });
    emp_menu->addAction(edit_action_);

    remove_action_ = new QAction("&Remove Selected", this);
    remove_action_->setShortcut(QKeySequence::Delete);
    QObject::connect(remove_action_, &QAction::triggered, this, [this]() { onRemoveSelected(); });
    emp_menu->addAction(remove_action_);

    emp_menu->addSeparator();

    undo_action_ = new QAction("&Undo", this);
    undo_action_->setShortcut(QKeySequence::Undo);
    QObject::connect(undo_action_, &QAction::triggered, this, [this]() { onUndo(); });
    emp_menu->addAction(undo_action_);

    auto* find_act = new QAction("&Find Employee", this);
    find_act->setShortcut(QKeySequence::Find);
    QObject::connect(find_act, &QAction::triggered, this, [this]() { search_edit_->setFocus(); });
    emp_menu->addAction(find_act);

    auto* view_menu = menuBar()->addMenu("&View");
    auto* theme_group = new QActionGroup(this);

    light_theme_action_ = new QAction("&Light Theme", this);
    light_theme_action_->setCheckable(true);
    light_theme_action_->setChecked(true);
    theme_group->addAction(light_theme_action_);
    QObject::connect(light_theme_action_, &QAction::triggered, this, [this]() {
        applyTheme(ThemeMode::Light);
    });
    view_menu->addAction(light_theme_action_);

    dark_theme_action_ = new QAction("&Dark Theme", this);
    dark_theme_action_->setCheckable(true);
    theme_group->addAction(dark_theme_action_);
    QObject::connect(dark_theme_action_, &QAction::triggered, this, [this]() {
        applyTheme(ThemeMode::Dark);
    });
    view_menu->addAction(dark_theme_action_);

    view_menu->addSeparator();

    auto* tech_act = new QAction("Toggle &Technical Details", this);
    tech_act->setShortcut(QKeySequence("Ctrl+D"));
    QObject::connect(tech_act, &QAction::triggered, this, [this]() {
        setTechDetailsExpanded(!tech_drawer_->isVisible());
    });
    view_menu->addAction(tech_act);
}

void MainWindow::buildUi() {
    auto* central = new QWidget(this);
    setCentralWidget(central);

    auto* root = new QVBoxLayout(central);
    root->setContentsMargins(16, 12, 16, 10);
    root->setSpacing(10);

    // Top USB source bar
    auto* usb_panel = new QFrame();
    usb_panel->setObjectName("surfacePanel");
    auto* usb_vbox = new QVBoxLayout(usb_panel);
    usb_vbox->setContentsMargins(12, 10, 12, 10);
    usb_vbox->setSpacing(6);

    auto* usb_row = new QHBoxLayout();
    usb_row->setSpacing(8);

    auto* usb_lbl = new QLabel("USB Drive / Folder:");
    QFont heading_font = usb_lbl->font();
    heading_font.setWeight(QFont::Medium);
    usb_lbl->setFont(heading_font);

    folder_edit_ = new QLineEdit();
    folder_edit_->setReadOnly(true);
    folder_edit_->setAccessibleName("Active USB drive or folder");

    select_usb_btn_ = new QPushButton("Select USB Drive...");
    select_usb_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(select_usb_btn_, &QPushButton::clicked, this, [this]() { onSelectUsbDrive(); });

    refresh_btn_ = new QPushButton("Refresh");
    refresh_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(refresh_btn_, &QPushButton::clicked, this, [this]() { onRefresh(); });

    usb_row->addWidget(usb_lbl);
    usb_row->addWidget(folder_edit_, 1);
    usb_row->addWidget(select_usb_btn_);
    usb_row->addWidget(refresh_btn_);
    usb_vbox->addLayout(usb_row);

    summary_label_ = new QLabel("No USB drive loaded");
    QFont caption_font = summary_label_->font();
    caption_font.setPointSize(std::max(9, caption_font.pointSize() - 1));
    summary_label_->setFont(caption_font);
    usb_vbox->addWidget(summary_label_);

    root->addWidget(usb_panel);

    main_tabs_ = new QTabWidget();
    auto* employees_page = new QWidget();
    auto* emp_root = new QVBoxLayout(employees_page);
    emp_root->setContentsMargins(0, 8, 0, 0);
    emp_root->setSpacing(10);

    // Action strip with one clear primary CTA
    auto* action_row = new QHBoxLayout();
    action_row->setSpacing(8);

    add_btn_ = new QPushButton("+ Add Employee");
    add_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(add_btn_, &QPushButton::clicked, this, [this]() { onAddEmployee(); });

    edit_btn_ = new QPushButton("Edit");
    edit_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(edit_btn_, &QPushButton::clicked, this, [this]() { onEditSelected(); });

    remove_btn_ = new QPushButton("Remove");
    remove_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(remove_btn_, &QPushButton::clicked, this, [this]() { onRemoveSelected(); });

    undo_btn_ = new QPushButton("Undo");
    undo_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(undo_btn_, &QPushButton::clicked, this, [this]() { onUndo(); });

    import_csv_btn_ = new QPushButton("Import CSV...");
    import_csv_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(import_csv_btn_, &QPushButton::clicked, this, [this]() { onImportCsv(); });

    export_csv_btn_ = new QPushButton("Export CSV...");
    export_csv_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(export_csv_btn_, &QPushButton::clicked, this, [this]() { onExportCsv(); });

    search_edit_ = new QLineEdit();
    search_edit_->setPlaceholderText("Search by ID or Name (Ctrl+F)");
    search_edit_->setClearButtonEnabled(true);
    search_edit_->setAccessibleName("Search employees by ID or Name");
    QObject::connect(search_edit_, &QLineEdit::textChanged, this, [this](const QString& q) {
        filterEmployees(q);
    });

    save_usb_btn_ = new QPushButton("Save to USB Drive");
    save_usb_btn_->setObjectName("primaryButton");
    save_usb_btn_->setCursor(Qt::PointingHandCursor);
    QObject::connect(save_usb_btn_, &QPushButton::clicked, this, [this]() { onSaveToUsb(false); });

    action_row->addWidget(add_btn_);
    action_row->addWidget(edit_btn_);
    action_row->addWidget(remove_btn_);
    action_row->addWidget(undo_btn_);
    action_row->addWidget(import_csv_btn_);
    action_row->addWidget(export_csv_btn_);
    action_row->addWidget(search_edit_, 1);
    action_row->addWidget(save_usb_btn_);
    emp_root->addLayout(action_row);

    // Conditional problem banner (hidden when zero errors and zero warnings)
    problem_banner_btn_ = new QPushButton();
    problem_banner_btn_->setCursor(Qt::PointingHandCursor);
    problem_banner_btn_->setVisible(false);
    QObject::connect(problem_banner_btn_, &QPushButton::clicked, this, [this]() {
        onJumpToFirstProblem();
    });
    emp_root->addWidget(problem_banner_btn_);

    // Main stacked states: Data (0), Empty (1), Loading (2), Error (3)
    stack_ = new QStackedWidget();

    table_ = new QTableWidget(0, 5);
    table_->setHorizontalHeaderLabels({"Employee ID", "Employee Name", "Role", "Biometrics", "Status"});
    table_->setSelectionBehavior(QAbstractItemView::SelectRows);
    table_->setSelectionMode(QAbstractItemView::SingleSelection);
    table_->setEditTriggers(QAbstractItemView::NoEditTriggers);
    table_->setAlternatingRowColors(true);
    table_->verticalHeader()->setVisible(false);
    table_->verticalHeader()->setDefaultSectionSize(30);
    table_->horizontalHeader()->setSectionResizeMode(QHeaderView::ResizeToContents);
    table_->horizontalHeader()->setSectionResizeMode(1, QHeaderView::Stretch);
    table_->setAccessibleName("Employees table");
    QObject::connect(table_, &QTableWidget::itemSelectionChanged, this, [this]() {
        updateInspectorForSelectedRow();
    });
    QObject::connect(table_, &QTableWidget::cellDoubleClicked, this, [this](int, int) {
        onEditSelected();
    });
    stack_->addWidget(table_);

    // Empty state page
    auto* empty_page = new QFrame();
    empty_page->setObjectName("surfacePanel");
    auto* empty_layout = new QVBoxLayout(empty_page);
    empty_layout->setAlignment(Qt::AlignCenter);
    empty_layout->setSpacing(12);
    auto* empty_title = new QLabel("No USB drive loaded");
    QFont page_h_font = empty_title->font();
    page_h_font.setPointSize(14);
    page_h_font.setWeight(QFont::Medium);
    empty_title->setFont(page_h_font);
    empty_title->setAlignment(Qt::AlignCenter);
    auto* empty_desc = new QLabel(
        "Plug in your BK100 Pro FAT32 USB flash drive and click Select USB Drive.");
    empty_desc->setAlignment(Qt::AlignCenter);
    empty_desc->setWordWrap(true);
    auto* empty_btn = new QPushButton("Select USB Drive...");
    empty_btn->setObjectName("primaryButton");
    empty_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(empty_btn, &QPushButton::clicked, this, [this]() { onSelectUsbDrive(); });
    empty_layout->addWidget(empty_title);
    empty_layout->addWidget(empty_desc);
    empty_layout->addWidget(empty_btn, 0, Qt::AlignCenter);
    stack_->addWidget(empty_page);

    // Loading state page
    auto* loading_page = new QFrame();
    loading_page->setObjectName("surfacePanel");
    auto* loading_layout = new QVBoxLayout(loading_page);
    loading_layout->setAlignment(Qt::AlignCenter);
    loading_label_ = new QLabel("Reading employee data from USB drive...");
    loading_label_->setFont(page_h_font);
    loading_label_->setAlignment(Qt::AlignCenter);
    loading_layout->addWidget(loading_label_);
    stack_->addWidget(loading_page);

    // Error state page
    auto* error_page = new QFrame();
    error_page->setObjectName("surfacePanel");
    auto* error_layout = new QVBoxLayout(error_page);
    error_layout->setAlignment(Qt::AlignCenter);
    error_layout->setSpacing(12);
    auto* error_title = new QLabel("Could not read USB employee data");
    error_title->setFont(page_h_font);
    error_title->setAlignment(Qt::AlignCenter);
    error_detail_label_ = new QLabel();
    error_detail_label_->setAlignment(Qt::AlignCenter);
    error_detail_label_->setWordWrap(true);
    auto* err_btns = new QHBoxLayout();
    auto* err_select_btn = new QPushButton("Select USB Drive...");
    err_select_btn->setObjectName("primaryButton");
    err_select_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(err_select_btn, &QPushButton::clicked, this, [this]() { onSelectUsbDrive(); });
    auto* err_retry_btn = new QPushButton("Refresh");
    err_retry_btn->setCursor(Qt::PointingHandCursor);
    QObject::connect(err_retry_btn, &QPushButton::clicked, this, [this]() { onRefresh(); });
    err_btns->addWidget(err_select_btn);
    err_btns->addWidget(err_retry_btn);
    error_layout->addWidget(error_title);
    error_layout->addWidget(error_detail_label_);
    error_layout->addLayout(err_btns);
    stack_->addWidget(error_page);

    emp_root->addWidget(stack_, 1);

    // Collapsible Technical Details drawer (collapsed by default for non-technical staff)
    auto* tech_bar = new QHBoxLayout();
    tech_toggle_btn_ = new QPushButton("> Technical Details (Ctrl+D)");
    tech_toggle_btn_->setCursor(Qt::PointingHandCursor);
    tech_toggle_btn_->setCheckable(true);
    tech_toggle_btn_->setChecked(false);
    QObject::connect(tech_toggle_btn_, &QPushButton::toggled, this, [this](bool checked) {
        setTechDetailsExpanded(checked);
    });
    tech_bar->addWidget(tech_toggle_btn_);
    tech_bar->addStretch(1);
    emp_root->addLayout(tech_bar);

    tech_drawer_ = new QWidget();
    tech_drawer_->setVisible(false);
    auto* tech_layout = new QVBoxLayout(tech_drawer_);
    tech_layout->setContentsMargins(0, 0, 0, 0);

    tech_tabs_ = new QTabWidget();

    // Tab 1: 72-Byte Record Inspector
    auto* insp_widget = new QWidget();
    auto* insp_vbox = new QVBoxLayout(insp_widget);
    insp_vbox->setContentsMargins(10, 8, 10, 8);
    insp_vbox->setSpacing(6);

    auto* grid = new QGridLayout();
    grid->setHorizontalSpacing(16);
    grid->setVerticalSpacing(4);
    auto make_val = []() {
        auto* l = new QLabel("-");
        l->setTextInteractionFlags(Qt::TextSelectableByMouse);
        return l;
    };
    insp_uid_ = make_val();
    insp_user_id_ = make_val();
    insp_name_ = make_val();
    insp_role_ = make_val();
    insp_pwd_ = make_val();
    insp_card_ = make_val();
    insp_group_ = make_val();
    insp_bio_ = make_val();

    grid->addWidget(new QLabel("Internal Slot (PIN):"), 0, 0);
    grid->addWidget(insp_uid_, 0, 1);
    grid->addWidget(new QLabel("Employee ID (PIN2):"), 0, 2);
    grid->addWidget(insp_user_id_, 0, 3);
    grid->addWidget(new QLabel("Name:"), 1, 0);
    grid->addWidget(insp_name_, 1, 1);
    grid->addWidget(new QLabel("Role:"), 1, 2);
    grid->addWidget(insp_role_, 1, 3);
    grid->addWidget(new QLabel("Passcode:"), 2, 0);
    grid->addWidget(insp_pwd_, 2, 1);
    grid->addWidget(new QLabel("Card #:"), 2, 2);
    grid->addWidget(insp_card_, 2, 3);
    grid->addWidget(new QLabel("Group:"), 3, 0);
    grid->addWidget(insp_group_, 3, 1);
    grid->addWidget(new QLabel("Biometrics:"), 3, 2);
    grid->addWidget(insp_bio_, 3, 3);
    grid->setColumnStretch(1, 1);
    grid->setColumnStretch(3, 1);
    insp_vbox->addLayout(grid);

    hex_view_ = new QPlainTextEdit();
    hex_view_->setReadOnly(true);
    hex_view_->setLineWrapMode(QPlainTextEdit::NoWrap);
    hex_view_->setFont(QFontDatabase::systemFont(QFontDatabase::FixedFont));
    hex_view_->setMinimumHeight(96);
    hex_view_->setMaximumHeight(120);
    hex_view_->setPlaceholderText("Select an employee row to inspect raw 72-byte user.dat bytes.");
    insp_vbox->addWidget(hex_view_);
    tech_tabs_->addTab(insp_widget, "72-Byte Record Inspector");

    // Tab 2: System & Integrity Checks
    auto* checks_widget = new QWidget();
    auto* checks_vbox = new QVBoxLayout(checks_widget);
    checks_vbox->setContentsMargins(10, 8, 10, 8);
    checks_vbox->setSpacing(6);

    sys_meta_label_ = new QLabel();
    sys_meta_label_->setWordWrap(true);
    checks_vbox->addWidget(sys_meta_label_);

    checks_list_ = new QListWidget();
    QObject::connect(checks_list_, &QListWidget::itemClicked, this, [this](QListWidgetItem* item) {
        const int uid = item->data(Qt::UserRole).toInt();
        if (uid > 0) {
            selectRowByUid(static_cast<std::uint16_t>(uid));
        }
    });
    checks_vbox->addWidget(checks_list_, 1);
    tech_tabs_->addTab(checks_widget, "System && Integrity Checks");

    tech_layout->addWidget(tech_tabs_);
    tech_drawer_->setMaximumHeight(250);
    emp_root->addWidget(tech_drawer_);

    main_tabs_->addTab(employees_page, "Employees");
    dtr_tab_ = new DtrTab(this);
    main_tabs_->addTab(dtr_tab_, "Attendance DTR");
    config_tab_ = new ConfigTab(this);
    main_tabs_->addTab(config_tab_, "Device Settings");
    QObject::connect(main_tabs_, &QTabWidget::currentChanged, this, [this](int index) {
        if (index == 2 && config_tab_) {
            config_tab_->refreshFromRust();
        }
    });
    root->addWidget(main_tabs_, 1);
}

void MainWindow::applyTheme(ThemeMode mode) {
    theme_ = mode;
    if (light_theme_action_ && dark_theme_action_) {
        light_theme_action_->setChecked(mode == ThemeMode::Light);
        dark_theme_action_->setChecked(mode == ThemeMode::Dark);
    }

    QPalette pal;
    if (mode == ThemeMode::Dark) {
        pal.setColor(QPalette::Window, QColor("#111827"));
        pal.setColor(QPalette::WindowText, QColor("#F9FAFB"));
        pal.setColor(QPalette::Base, QColor("#1F2937"));
        pal.setColor(QPalette::AlternateBase, QColor("#18212F"));
        pal.setColor(QPalette::Text, QColor("#F9FAFB"));
        pal.setColor(QPalette::Button, QColor("#1F2937"));
        pal.setColor(QPalette::ButtonText, QColor("#F9FAFB"));
        pal.setColor(QPalette::Highlight, QColor("#2563EB"));
        pal.setColor(QPalette::HighlightedText, QColor("#FFFFFF"));
    } else {
        pal.setColor(QPalette::Window, QColor("#FFFFFF"));
        pal.setColor(QPalette::WindowText, QColor("#111827"));
        pal.setColor(QPalette::Base, QColor("#FFFFFF"));
        pal.setColor(QPalette::AlternateBase, QColor("#F8FAFC"));
        pal.setColor(QPalette::Text, QColor("#111827"));
        pal.setColor(QPalette::Button, QColor("#F8FAFC"));
        pal.setColor(QPalette::ButtonText, QColor("#111827"));
        pal.setColor(QPalette::Highlight, QColor("#1D4ED8"));
        pal.setColor(QPalette::HighlightedText, QColor("#FFFFFF"));
    }
    qApp->setPalette(pal);
    qApp->setStyleSheet(buildAppStyleSheet(mode));

    // Re-style problem banner and error text for active theme.
    if (problem_banner_btn_->isVisible()) {
        const QString banner_style =
            (snapshot_.error_count > 0)
                ? (mode == ThemeMode::Dark
                       ? "QPushButton { text-align: left; color: #FCA5A5; background-color: #450A0A; border: 1px solid #991B1B; border-radius: 4px; padding: 8px 10px; font-weight: 600; }"
                       : "QPushButton { text-align: left; color: #991B1B; background-color: #FEF2F2; border: 1px solid #FCA5A5; border-radius: 4px; padding: 8px 10px; font-weight: 600; }")
                : (mode == ThemeMode::Dark
                       ? "QPushButton { text-align: left; color: #FCD34D; background-color: #451A03; border: 1px solid #92400E; border-radius: 4px; padding: 8px 10px; font-weight: 600; }"
                       : "QPushButton { text-align: left; color: #92400E; background-color: #FFFBEB; border: 1px solid #FCD34D; border-radius: 4px; padding: 8px 10px; font-weight: 600; }");
        problem_banner_btn_->setStyleSheet(banner_style);
    }
    if (error_detail_label_) {
        error_detail_label_->setStyleSheet(statusBoxStyle("error", mode));
    }
    if (dtr_tab_) {
        dtr_tab_->applyTheme(mode);
    }
    if (config_tab_) {
        config_tab_->applyTheme(mode);
    }
}

void MainWindow::setTechDetailsExpanded(bool expanded) {
    tech_drawer_->setVisible(expanded);
    tech_toggle_btn_->blockSignals(true);
    tech_toggle_btn_->setChecked(expanded);
    tech_toggle_btn_->setText(
        expanded ? "v Technical Details (Ctrl+D)" : "> Technical Details (Ctrl+D)");
    tech_toggle_btn_->blockSignals(false);
}

void MainWindow::loadFolderPath(const QString& folder, bool confirm_discard) {
    if (confirm_discard && !confirmDiscardIfDirty()) {
        return;
    }

    stack_->setCurrentIndex(2); // Loading state
    qApp->processEvents();

    const std::string folder_std = folder.toStdString();
    const ActionResult res = rust_load_folder(folder_std);
    if (!res.ok) {
        snapshot_ = rust_get_snapshot();
        folder_edit_->setText(folder);
    }
    refreshFromRust();
}

void MainWindow::clearToEmptyState() {
    snapshot_ = rust_clear_session();
    folder_edit_->clear();
    refreshFromRust();
}

void MainWindow::refreshFromRust(std::uint16_t select_uid) {
    const std::uint16_t prev_uid = select_uid != 0 ? select_uid : selectedUid();
    snapshot_ = rust_get_snapshot();
    updateWindowTitle();

    const QString view = QString::fromStdString(std::string(snapshot_.view_state));
    summary_label_->setText(QString::fromStdString(std::string(snapshot_.summary_text)));

    if (!snapshot_.folder_display.empty()) {
        folder_edit_->setText(QString::fromStdString(std::string(snapshot_.folder_display)));
    }

    const bool has_loaded = (view == "loaded");
    add_btn_->setEnabled(has_loaded);
    import_csv_btn_->setEnabled(has_loaded);
    import_csv_action_->setEnabled(has_loaded);
    export_csv_btn_->setEnabled(has_loaded && !snapshot_.employees.empty());
    export_csv_action_->setEnabled(has_loaded && !snapshot_.employees.empty());
    undo_btn_->setEnabled(has_loaded && snapshot_.can_undo);
    undo_action_->setEnabled(has_loaded && snapshot_.can_undo);
    save_usb_btn_->setEnabled(has_loaded && snapshot_.can_save);
    save_action_->setEnabled(has_loaded && snapshot_.can_save);
    save_copy_action_->setEnabled(has_loaded && snapshot_.can_save);

    if (view == "empty") {
        problem_banner_btn_->setVisible(false);
        stack_->setCurrentIndex(1);
        edit_btn_->setEnabled(false);
        remove_btn_->setEnabled(false);
        edit_action_->setEnabled(false);
        remove_action_->setEnabled(false);
        if (dtr_tab_) {
            dtr_tab_->refreshFromRust(true);
        }
        if (config_tab_) {
            config_tab_->refreshFromRust();
        }
        statusBar()->showMessage("Plug in a FAT32 USB drive and click Select USB Drive.");
        return;
    }

    if (view == "error") {
        problem_banner_btn_->setVisible(false);
        error_detail_label_->setText(QString::fromStdString(std::string(snapshot_.error_message)));
        error_detail_label_->setStyleSheet(statusBoxStyle("error", theme_));
        stack_->setCurrentIndex(3);
        edit_btn_->setEnabled(false);
        remove_btn_->setEnabled(false);
        edit_action_->setEnabled(false);
        remove_action_->setEnabled(false);
        if (dtr_tab_) {
            dtr_tab_->refreshFromRust(true);
        }
        if (config_tab_) {
            config_tab_->refreshFromRust();
        }
        statusBar()->showMessage("Could not load USB folder.");
        return;
    }

    // Loaded state
    stack_->setCurrentIndex(0);

    // Populate table cleanly with sorting paused during insert.
    table_->setSortingEnabled(false);
    table_->setRowCount(static_cast<int>(snapshot_.employees.size()));
    for (int r = 0; r < static_cast<int>(snapshot_.employees.size()); ++r) {
        const auto& emp = snapshot_.employees[static_cast<size_t>(r)];
        const QString emp_id_str = emp.user_id.empty()
                                       ? QString("(empty)")
                                       : QString::fromStdString(std::string(emp.user_id));
        const QString emp_name_str = emp.name.empty()
                                         ? QString("(empty)")
                                         : QString::fromStdString(std::string(emp.name));

        auto* id_item = new QTableWidgetItem(emp_id_str);
        id_item->setData(Qt::UserRole, static_cast<int>(emp.uid));
        table_->setItem(r, 0, id_item);
        table_->setItem(r, 1, new QTableWidgetItem(emp_name_str));
        table_->setItem(r, 2, new QTableWidgetItem(QString::fromStdString(std::string(emp.role_label))));
        table_->setItem(r, 3, new QTableWidgetItem(QString::fromStdString(std::string(emp.biometrics))));
        table_->setItem(r, 4, new QTableWidgetItem(QString::fromStdString(std::string(emp.status))));
    }
    table_->setSortingEnabled(true);
    filterEmployees(search_edit_->text());

    // Problem banner (errors or warnings)
    const size_t total_problems = snapshot_.error_count + snapshot_.warning_count;
    if (total_problems > 0) {
        QString first_msg;
        for (const auto& f : snapshot_.findings) {
            if (f.severity == "error" || f.severity == "warning") {
                first_msg = QString::fromStdString(std::string(f.message));
                break;
            }
        }
        const QString prefix = snapshot_.error_count > 0
                                   ? QString("[Error] %1 blocking problem(s): ").arg(snapshot_.error_count)
                                   : QString("[Warning] %1 notice(s): ").arg(snapshot_.warning_count);
        problem_banner_btn_->setText(prefix + first_msg + "  (Click to inspect)");
        problem_banner_btn_->setVisible(true);
    } else {
        problem_banner_btn_->setVisible(false);
    }
    applyTheme(theme_);

    // Technical Details: system metadata + checks
    QStringList file_parts;
    for (const auto& f : snapshot_.files) {
        file_parts << QString("%1 (%2 B)")
                          .arg(QString::fromStdString(std::string(f.name)))
                          .arg(f.size_bytes);
    }
    const QString serial = snapshot_.device_serial.empty()
                               ? QString("Not recorded")
                               : QString::fromStdString(std::string(snapshot_.device_serial));
    const QString ts = snapshot_.backup_timestamp.empty()
                           ? QString("Not recorded")
                           : QString::fromStdString(std::string(snapshot_.backup_timestamp));
    sys_meta_label_->setText(
        QString("Device S/N: %1  |  Backup Time: %2  |  template.fp10.1: %3\nFiles: %4")
            .arg(serial)
            .arg(ts)
            .arg(QString::fromStdString(std::string(snapshot_.fp10_1_status)))
            .arg(file_parts.join(", ")));

    checks_list_->clear();
    for (const auto& p : snapshot_.preflight) {
        const QString tag = QString::fromStdString(std::string(p.severity)).toUpper();
        auto* item = new QListWidgetItem(
            QString("[%1] %2").arg(tag, QString::fromStdString(std::string(p.message))));
        checks_list_->addItem(item);
    }
    for (const auto& f : snapshot_.findings) {
        const QString tag = QString::fromStdString(std::string(f.severity)).toUpper();
        auto* item = new QListWidgetItem(
            QString("[%1] %2").arg(tag, QString::fromStdString(std::string(f.message))));
        item->setData(Qt::UserRole, static_cast<int>(f.uid));
        checks_list_->addItem(item);
    }

    // Restore selection or pick first visible row
    if (prev_uid == 0 || !selectRowByUid(prev_uid)) {
        if (table_->rowCount() > 0) {
            for (int r = 0; r < table_->rowCount(); ++r) {
                if (!table_->isRowHidden(r)) {
                    table_->selectRow(r);
                    break;
                }
            }
        }
    }
    updateInspectorForSelectedRow();
    if (dtr_tab_) {
        dtr_tab_->refreshFromRust(true);
    }
    if (config_tab_) {
        config_tab_->refreshFromRust();
    }
    statusBar()->showMessage(QString::fromStdString(std::string(snapshot_.summary_text)));
}

void MainWindow::updateWindowTitle() {
    const QString base = "ZKTeco BK100Pro for DPWH R-IX";
    setWindowTitle(snapshot_.is_dirty ? base + " *" : base);
}

void MainWindow::filterEmployees(const QString& query) {
    const QString q = query.trimmed().toLower();
    for (int r = 0; r < table_->rowCount(); ++r) {
        if (q.isEmpty()) {
            table_->setRowHidden(r, false);
            continue;
        }
        bool matched = false;
        for (int c = 0; c < table_->columnCount(); ++c) {
            if (auto* item = table_->item(r, c)) {
                if (item->text().toLower().contains(q)) {
                    matched = true;
                    break;
                }
            }
        }
        table_->setRowHidden(r, !matched);
    }
}

int MainWindow::visibleRowCount() const {
    int count = 0;
    for (int r = 0; r < table_->rowCount(); ++r) {
        if (!table_->isRowHidden(r)) {
            ++count;
        }
    }
    return count;
}

bool MainWindow::selectRowByUid(std::uint16_t uid) {
    for (int r = 0; r < table_->rowCount(); ++r) {
        if (auto* item = table_->item(r, 0)) {
            if (item->data(Qt::UserRole).toUInt() == uid) {
                table_->setRowHidden(r, false);
                table_->selectRow(r);
                table_->scrollToItem(item);
                return true;
            }
        }
    }
    return false;
}

std::uint16_t MainWindow::selectedUid() const {
    const int row = table_->currentRow();
    if (row < 0) {
        return 0;
    }
    auto* item = table_->item(row, 0);
    return item ? static_cast<std::uint16_t>(item->data(Qt::UserRole).toUInt()) : 0;
}

const EmployeeRow* MainWindow::findEmployeeByUid(std::uint16_t uid) const {
    for (const auto& emp : snapshot_.employees) {
        if (emp.uid == uid) {
            return &emp;
        }
    }
    return nullptr;
}

void MainWindow::updateInspectorForSelectedRow() {
    const std::uint16_t uid = selectedUid();
    const EmployeeRow* emp = uid != 0 ? findEmployeeByUid(uid) : nullptr;
    const bool has_sel = (emp != nullptr);

    edit_btn_->setEnabled(has_sel);
    remove_btn_->setEnabled(has_sel);
    edit_action_->setEnabled(has_sel);
    remove_action_->setEnabled(has_sel);

    if (!emp) {
        insp_uid_->setText("-");
        insp_user_id_->setText("-");
        insp_name_->setText("-");
        insp_role_->setText("-");
        insp_pwd_->setText("-");
        insp_card_->setText("-");
        insp_group_->setText("-");
        insp_bio_->setText("-");
        hex_view_->clear();
        return;
    }

    insp_uid_->setText(QString("%1 (0x%2)").arg(emp->uid).arg(emp->uid, 4, 16, QChar('0')));
    insp_user_id_->setText(
        emp->user_id.empty() ? "(empty)" : QString::fromStdString(std::string(emp->user_id)));
    insp_name_->setText(
        emp->name.empty() ? "(empty)" : QString::fromStdString(std::string(emp->name)));
    insp_role_->setText(
        QString("%1 (%2)").arg(QString::fromStdString(std::string(emp->role_label))).arg(emp->privilege));
    insp_pwd_->setText(
        emp->password.empty() ? "(none)" : QString::fromStdString(std::string(emp->password)));
    insp_card_->setText(emp->card == 0 ? "(none)" : QString::number(emp->card));
    insp_group_->setText(QString::number(emp->group));
    insp_bio_->setText(QString::fromStdString(std::string(emp->biometrics_tech)));
    hex_view_->setPlainText(QString::fromStdString(std::string(emp->hex_dump)));
}

bool MainWindow::confirmDiscardIfDirty() {
    if (!snapshot_.is_dirty) {
        return true;
    }
    const auto reply = QMessageBox::question(
        this,
        "Unsaved Changes",
        "You have employee changes not yet saved to the USB drive. Discard them?",
        QMessageBox::Discard | QMessageBox::Cancel,
        QMessageBox::Cancel);
    return reply == QMessageBox::Discard;
}

void MainWindow::closeEvent(QCloseEvent* event) {
    if (confirmDiscardIfDirty()) {
        event->accept();
    } else {
        event->ignore();
    }
}

void MainWindow::onSelectUsbDrive() {
    const QString cur = QString::fromStdString(std::string(snapshot_.folder_path));
    UsbSelectDialog dlg(cur, this);
    if (dlg.exec() == QDialog::Accepted && !dlg.selectedFolder().isEmpty()) {
        loadFolderPath(dlg.selectedFolder(), true);
    }
}

void MainWindow::onRefresh() {
    const QString cur = QString::fromStdString(std::string(snapshot_.folder_path));
    if (!cur.isEmpty()) {
        loadFolderPath(cur, true);
    } else if (!folder_edit_->text().isEmpty()) {
        loadFolderPath(folder_edit_->text(), false);
    } else {
        onSelectUsbDrive();
    }
}

void MainWindow::onAddEmployee() {
    if (snapshot_.view_state != "loaded") {
        return;
    }
    EmployeeDialog dlg(
        false,
        nullptr,
        snapshot_.next_safe_uid,
        QString::fromStdString(std::string(snapshot_.suggested_user_id)),
        theme_,
        this);
    if (dlg.exec() != QDialog::Accepted) {
        return;
    }

    const std::uint16_t new_uid = dlg.selectedUid();
    const std::string user_id = dlg.userId().toStdString();
    const std::string name = dlg.employeeName().toStdString();
    const std::string pwd = dlg.password().toStdString();
    const std::string card = dlg.cardNumber().toStdString();

    const ActionResult res =
        rust_add_employee(new_uid, user_id, name, dlg.privilege(), pwd, card, dlg.accessGroup());
    if (!res.ok) {
        QMessageBox::warning(
            this, "Could Not Add Employee", QString::fromStdString(std::string(res.message)));
        return;
    }
    refreshFromRust(new_uid);
}

void MainWindow::onEditSelected() {
    const std::uint16_t uid = selectedUid();
    const EmployeeRow* existing = findEmployeeByUid(uid);
    if (!existing) {
        return;
    }
    EmployeeDialog dlg(true, existing, existing->uid, QString(), theme_, this);
    if (dlg.exec() != QDialog::Accepted) {
        return;
    }

    const std::string user_id = dlg.userId().toStdString();
    const std::string name = dlg.employeeName().toStdString();
    const std::string pwd = dlg.password().toStdString();
    const std::string card = dlg.cardNumber().toStdString();

    const ActionResult res =
        rust_edit_employee(uid, user_id, name, dlg.privilege(), pwd, card, dlg.accessGroup());
    if (!res.ok) {
        QMessageBox::warning(
            this, "Could Not Update Employee", QString::fromStdString(std::string(res.message)));
        return;
    }
    refreshFromRust(uid);
}

void MainWindow::onRemoveSelected() {
    const std::uint16_t uid = selectedUid();
    const EmployeeRow* existing = findEmployeeByUid(uid);
    if (!existing) {
        return;
    }

    const bool has_bio = existing->biometrics != "Not enrolled yet";
    if (has_bio) {
        const auto reply = QMessageBox::warning(
            this,
            "Remove Employee with Biometrics",
            QString("Employee ID %1 (%2) has saved biometrics (%3).\n\n"
                    "Removing them from user.dat will unlink those fingerprints or face data on the DTR. "
                    "Continue?")
                .arg(QString::fromStdString(std::string(existing->user_id)))
                .arg(existing->name.empty() ? QString("no name") : QString::fromStdString(std::string(existing->name)))
                .arg(QString::fromStdString(std::string(existing->biometrics))),
            QMessageBox::Yes | QMessageBox::Cancel,
            QMessageBox::Cancel);
        if (reply != QMessageBox::Yes) {
            return;
        }
    }

    const ActionResult res = rust_remove_employee(uid);
    if (!res.ok) {
        QMessageBox::warning(
            this, "Could Not Remove Employee", QString::fromStdString(std::string(res.message)));
        return;
    }
    refreshFromRust();
    statusBar()->showMessage(QString::fromStdString(std::string(res.message)));
}

void MainWindow::onUndo() {
    const ActionResult res = rust_undo();
    if (res.ok) {
        refreshFromRust();
        statusBar()->showMessage(QString::fromStdString(std::string(res.message)));
    }
}

void MainWindow::onImportCsv() {
    if (snapshot_.view_state != "loaded") {
        return;
    }
    const QString csv_file = QFileDialog::getOpenFileName(
        this,
        "Import Employees from CSV",
        QString::fromStdString(std::string(snapshot_.folder_path)),
        "CSV Files (*.csv);;All Files (*)");
    if (csv_file.isEmpty()) {
        return;
    }

    const std::string csv_std = csv_file.toStdString();
    const CsvPreviewResult preview = rust_preview_csv(csv_std);
    if (!preview.ok) {
        QMessageBox::warning(
            this,
            "Could Not Read CSV File",
            QString::fromStdString(std::string(preview.error_message)));
        return;
    }

    CsvImportDialog dlg(preview, theme_, this);
    if (dlg.exec() != QDialog::Accepted) {
        return;
    }

    const ActionResult commit = rust_commit_csv();
    if (!commit.ok) {
        QMessageBox::warning(
            this, "Import Failed", QString::fromStdString(std::string(commit.message)));
        return;
    }
    refreshFromRust();
    statusBar()->showMessage(QString::fromStdString(std::string(commit.message)));
}

void MainWindow::onExportCsv() {
    if (snapshot_.view_state != "loaded") {
        return;
    }
    const QString default_path =
        QString::fromStdString(std::string(snapshot_.folder_path)) + "/employees_roster.csv";
    const QString out_file = QFileDialog::getSaveFileName(
        this, "Export Employee Roster to CSV", default_path, "CSV Files (*.csv)");
    if (out_file.isEmpty()) {
        return;
    }

    const std::string out_std = out_file.toStdString();
    const ActionResult res = rust_export_csv(out_std);
    if (!res.ok) {
        QMessageBox::warning(
            this, "Export Failed", QString::fromStdString(std::string(res.message)));
        return;
    }
    statusBar()->showMessage(QString::fromStdString(std::string(res.message)));
}

void MainWindow::onSaveToUsb(bool choose_another_folder) {
    if (snapshot_.view_state != "loaded") {
        return;
    }
    QString target_dir;
    if (choose_another_folder) {
        target_dir = QFileDialog::getExistingDirectory(
            this,
            "Choose USB Root or Target Folder",
            QString::fromStdString(std::string(snapshot_.folder_path)));
        if (target_dir.isEmpty()) {
            return;
        }
    }

    const std::string target_std = target_dir.toStdString();
    const ActionResult res = rust_save_to_usb(target_std);
    if (!res.ok) {
        QMessageBox::critical(
            this, "Save Failed", QString::fromStdString(std::string(res.message)));
        return;
    }

    refreshFromRust();
    QString detail = QString::fromStdString(std::string(res.message));
    if (!res.backup_path.empty()) {
        detail += QString("\n\nPrevious user.dat backed up locally on this PC:\n%1")
                      .arg(QString::fromStdString(std::string(res.backup_path)));
    }
    detail += "\n\nOn the BK100 Pro: plug in USB -> Menu -> USB Manager -> Upload -> User Data.";
    QMessageBox::information(this, "Saved to USB Drive", detail);
}

void MainWindow::onJumpToFirstProblem() {
    for (const auto& f : snapshot_.findings) {
        if ((f.severity == "error" || f.severity == "warning") && f.uid > 0) {
            selectRowByUid(f.uid);
            return;
        }
    }
    setTechDetailsExpanded(true);
    tech_tabs_->setCurrentIndex(1);
}

} // namespace bk100
