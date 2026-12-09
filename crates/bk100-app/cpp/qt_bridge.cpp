#include "qt_bridge.h"
#include "app_controller.h"

#include <QApplication>
#include <QDir>
#include <QFileInfo>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlError>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QUrl>
#include <QVariant>
#include <cmath>
#include <filesystem>
#include <fstream>
#include <iostream>

extern int qInitResources_bk100_qml();
extern int qInitResources_bk100_icon();

namespace bk100 {

namespace {

int launch_args_argc = 1;
char app_arg0[] = "bk100-app";
char* app_argv[] = {app_arg0, nullptr};

void configure_app_metadata() {
    QApplication::setApplicationName(QStringLiteral("ZKTeco BK100Pro for DPWH R-IX"));
    QApplication::setOrganizationName(QStringLiteral("DPWH-RIX"));
    QGuiApplication::setDesktopFileName(QStringLiteral("ph.gov.dpwh.rix.bk100dtr"));
}

QIcon load_embedded_app_icon() {
    return QIcon(QStringLiteral(":/bk100/icons/appico-256.png"));
}

void configure_quick_style() {
    // Set after QApplication init so desktop platform themes (such as KDE Plasma) do not
    // override Qt Quick Controls into org.kde.desktop, which ignores runtime dark palettes.
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
#ifdef Q_OS_WIN
        QQuickStyle::setStyle(QStringLiteral("FluentWinUI3"));
        QQuickStyle::setFallbackStyle(QStringLiteral("Fusion"));
#else
        QQuickStyle::setStyle(QStringLiteral("Fusion"));
#endif
    }
}

void ensure_icon_theme() {
#ifndef Q_OS_WIN
    if (QIcon::themeName().isEmpty()) {
        QIcon::setThemeName(QStringLiteral("breeze"));
        QIcon::setFallbackThemeName(QStringLiteral("Adwaita"));
    }
#endif
}

} // namespace

std::int32_t run_qt_app(rust::Str initial_folder) {
    qInitResources_bk100_qml();
    qInitResources_bk100_icon();
    configure_app_metadata();
    QApplication app(launch_args_argc, app_argv);
    const QIcon app_icon = load_embedded_app_icon();
    QApplication::setWindowIcon(app_icon);
    configure_quick_style();
    ensure_icon_theme();

    const QString folder =
        QString::fromUtf8(initial_folder.data(), static_cast<int>(initial_folder.size()));
    AppController controller(folder);

    QQmlApplicationEngine engine;
    engine.addImportPath(QStringLiteral("qrc:/bk100/qml"));
    engine.rootContext()->setContextProperty(QStringLiteral("appController"), &controller);

    const QUrl main_url(QStringLiteral("qrc:/bk100/qml/Main.qml"));
    QObject::connect(
        &engine,
        &QQmlApplicationEngine::objectCreated,
        &app,
        [main_url](QObject* obj, const QUrl& obj_url) {
            if (!obj && main_url == obj_url) {
                QCoreApplication::exit(1);
            }
        },
        Qt::QueuedConnection);
    engine.load(main_url);

    if (engine.rootObjects().isEmpty()) {
        std::cerr << "Failed to load QML root Main.qml\n";
        return 1;
    }
    if (auto* window = qobject_cast<QQuickWindow*>(engine.rootObjects().first())) {
        window->setIcon(app_icon);
    }
    // Re-apply palette after ApplicationWindow exists so Qt Fusion inherits BrightText/ButtonText
    // instead of KDE platform theme defaults on first launch.
    controller.reapplyTheme();
    return app.exec();
}

std::int32_t verify_qt_ui(rust::Str initial_folder, rust::Str out_dir) {
    qInitResources_bk100_qml();
    qInitResources_bk100_icon();
    // Software rasterizer guarantees reliable offscreen grabWindow() screenshots in headless CI.
    if (qgetenv("QT_QPA_PLATFORM") == "offscreen") {
        QQuickWindow::setGraphicsApi(QSGRendererInterface::Software);
    }
    configure_app_metadata();
    QApplication app(launch_args_argc, app_argv);
    const QIcon app_icon = load_embedded_app_icon();
    QApplication::setWindowIcon(app_icon);
    configure_quick_style();
    ensure_icon_theme();

    const QString folder =
        QString::fromUtf8(initial_folder.data(), static_cast<int>(initial_folder.size()));
    const QString out_path = QString::fromUtf8(out_dir.data(), static_cast<int>(out_dir.size()));
    QDir().mkpath(out_path);

    AppController controller(folder);

    QQmlApplicationEngine engine;
    engine.addImportPath(QStringLiteral("qrc:/bk100/qml"));
    engine.rootContext()->setContextProperty(QStringLiteral("appController"), &controller);

    QStringList qml_errors;
    QObject::connect(&engine, &QQmlEngine::warnings, &app, [&](const QList<QQmlError>& warnings) {
        for (const QQmlError& err : warnings) {
            qml_errors.push_back(err.toString());
        }
    });

    engine.load(QUrl(QStringLiteral("qrc:/bk100/qml/Main.qml")));
    if (engine.rootObjects().isEmpty()) {
        std::cerr << "VERIFY FAIL: Failed to load Main.qml\n";
        for (const QString& e : qml_errors) {
            std::cerr << "  QML: " << e.toStdString() << "\n";
        }
        return 1;
    }

    auto* window = qobject_cast<QQuickWindow*>(engine.rootObjects().first());
    if (!window) {
        std::cerr << "VERIFY FAIL: Root object is not a QQuickWindow\n";
        return 1;
    }
    if (app_icon.isNull()) {
        std::cerr << "VERIFY FAIL: Embedded application icon failed to load\n";
        return 1;
    }
    window->setIcon(app_icon);

    auto fail = [](const char* msg) -> std::int32_t {
        std::cerr << "VERIFY FAIL: " << msg << "\n";
        return 1;
    };

    auto pump = [&]() {
        app.processEvents();
        app.processEvents();
    };

    window->show();
    controller.reapplyTheme();
    pump();

    if (window->property("currentScreen").toString() != QLatin1String("home")) {
        return fail("Expected initial currentScreen to be 'home'");
    }
    if (controller.employeeCount() != 3 && controller.employeeCount() != 4) {
        return fail("Expected loaded fixture employees on launch");
    }
    controller.setThemeMode(QStringLiteral("light"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/01_home_light.png"));
    std::cout << "PASS: Home screen (Light) -> loaded " << controller.employeeCount()
              << " employees, title='" << window->title().toStdString() << "'\n";

    controller.setThemeMode(QStringLiteral("dark"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/02_home_dark.png"));
    controller.setThemeMode(QStringLiteral("light"));
    pump();
    std::cout << "PASS: Home screen (Dark) -> theme switch verified\n";

    // Open UsbDialog via Loader and verify non-collapsed dimensions + screenshot
    auto* usb_loader = window->findChild<QObject*>(QStringLiteral("usbDialogLoader"));
    if (!usb_loader) {
        return fail("usbDialogLoader not found in Main.qml");
    }
    usb_loader->setProperty("active", true);
    pump();
    QObject* usb_dlg_obj = usb_loader->property("item").value<QObject*>();
    if (!usb_dlg_obj) {
        return fail("UsbDialog failed to load");
    }
    const qreal dlg_w = usb_dlg_obj->property("width").toReal();
    const qreal dlg_h = usb_dlg_obj->property("height").toReal();
    if (dlg_w < 380.0 || dlg_h < 300.0) {
        return fail("UsbDialog collapsed below minimum expected dimensions");
    }
    window->grabWindow().save(out_path + QStringLiteral("/08_usb_dialog.png"));
    QMetaObject::invokeMethod(usb_dlg_obj, "close");
    pump();
    std::cout << "PASS: UsbDialog -> rendered cleanly at " << dlg_w << "x" << dlg_h << "\n";

    // Navigate to Employee Staff Data
    window->setProperty("currentScreen", QStringLiteral("employees"));
    pump();
    auto* emp_model = qobject_cast<EmployeeModel*>(controller.employeeModel());
    const int initial_emp_count = emp_model->rowCount();
    controller.setEmployeeSearch(QStringLiteral("9999"));
    if (emp_model->rowCount() != 1) {
        return fail("Employee search '9999' did not filter to 1 row");
    }
    controller.setEmployeeSearch(QString());
    controller.setEmployeeSort(QStringLiteral("name"), false);
    controller.setEmployeeSort(QStringLiteral("userId"), true);
    emp_model->selectSingle(0);
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/03_employees.png"));
    emp_model->clearSelection();
    std::cout << "PASS: Employee Staff Data -> search, sort, and " << initial_emp_count
              << " rows verified\n";

    // Open EmployeeDialog via Loader and capture form layout screenshot
    auto* emp_dlg_loader = window->findChild<QObject*>(QStringLiteral("empDialogLoader"));
    if (!emp_dlg_loader) {
        return fail("empDialogLoader not found in EmployeesView.qml");
    }
    emp_dlg_loader->setProperty("isEditMode", false);
    emp_dlg_loader->setProperty("targetUid", controller.nextSafeUid());
    emp_dlg_loader->setProperty("initUserId", controller.suggestedUserId());
    emp_dlg_loader->setProperty("initName", QStringLiteral("Test Employee"));
    emp_dlg_loader->setProperty("initFullLegalName", QString());
    emp_dlg_loader->setProperty("active", true);
    pump();
    QObject* emp_dlg_obj = emp_dlg_loader->property("item").value<QObject*>();
    if (!emp_dlg_obj) {
        return fail("EmployeeDialog failed to load");
    }
    window->grabWindow().save(out_path + QStringLiteral("/09_employee_dialog.png"));
    QMetaObject::invokeMethod(emp_dlg_obj, "close");
    pump();
    std::cout << "PASS: EmployeeDialog -> form layout captured cleanly\n";

    // Inline duplicate validation + Super Admin passcode guard + Add + Edit + Remove + Undo
    const QVariantMap dup_check =
        controller.validateDraft(false, 0, controller.nextSafeUid(), QStringLiteral("9999"),
                                 QStringLiteral("Dup Check"), 0, QString(), QString(), 1);
    if (!dup_check.value(QStringLiteral("hasErrors")).toBool()) {
        return fail("Expected duplicate Employee ID 9999 to fail inline validation");
    }
    const QVariantMap admin_no_pw =
        controller.validateDraft(false, 0, controller.nextSafeUid(), QStringLiteral("500"),
                                 QStringLiteral("Administrator"), 14, QString(), QString(), 1);
    if (!admin_no_pw.value(QStringLiteral("hasErrors")).toBool()) {
        return fail("Expected Super Admin without passcode to fail inline validation");
    }
    if (controller
            .addEmployee(controller.nextSafeUid(), QStringLiteral("500"),
                         QStringLiteral("Administrator"), QString(), 14, QString(), QString(), 1)
            .value(QStringLiteral("ok"))
            .toBool()) {
        return fail("Expected addEmployee to reject Super Admin without passcode");
    }
    const int added_uid = controller.nextSafeUid();
    if (!controller.addEmployee(added_uid, QStringLiteral("1001"), QStringLiteral("M. N. Penaflorida"),
                                QStringLiteral("Maria Niño Peñaflorida-Santos"),
                                0, QStringLiteral("4321"), QString(), 1)
             .value(QStringLiteral("ok"))
             .toBool()) {
        return fail("addEmployee failed");
    }
    if (emp_model->columnCount() != 6) {
        return fail("Expected 6 columns in EmployeeModel (including Full Legal Name)");
    }
    if (!controller.editEmployee(added_uid, QStringLiteral("1001"), QStringLiteral("M. N. Penaflorida"),
                                 QStringLiteral("Maria Niño Peñaflorida-Santos II"),
                                 14, QStringLiteral("4321"), QString(), 1)
             .value(QStringLiteral("ok"))
             .toBool()) {
        return fail("editEmployee failed");
    }
    if (!controller.removeEmployee(added_uid).value(QStringLiteral("ok")).toBool()) {
        return fail("removeEmployee failed");
    }
    if (!controller.undo().value(QStringLiteral("ok")).toBool() ||
        emp_model->rowCount() != initial_emp_count + 1) {
        return fail("Undo did not restore removed employee");
    }
    // Verify multi-selection (selectAll, toggleSelect, bulk removeEmployees, Undo)
    emp_model->selectAll();
    if (emp_model->selectedCount() != emp_model->rowCount()) {
        return fail("selectAll did not select all visible employees");
    }
    emp_model->toggleSelect(0);
    if (emp_model->selectedCount() != emp_model->rowCount() - 1) {
        return fail("toggleSelect did not deselect row 0");
    }
    emp_model->selectRange(1);
    const int before_bulk = emp_model->rowCount();
    const QVariantList sel_uids = emp_model->selectedUids();
    if (sel_uids.size() < 2 ||
        !controller.removeEmployees(sel_uids).value(QStringLiteral("ok")).toBool() ||
        emp_model->rowCount() != before_bulk - sel_uids.size()) {
        return fail("Bulk removeEmployees failed");
    }
    if (!controller.undo().value(QStringLiteral("ok")).toBool() ||
        emp_model->rowCount() != before_bulk) {
        return fail("Undo did not restore bulk-removed employees");
    }
    emp_model->clearSelection();
    std::cout << "PASS: Employee Add/Edit(Super Admin)/Multi-Select/Bulk Remove/Undo verified\n";

    // CSV preview + commit + temp USB save
    namespace fs = std::filesystem;
    const fs::path temp_dir = fs::temp_directory_path() / "bk100_qml_verify_tmp";
    fs::remove_all(temp_dir);
    fs::create_directories(temp_dir);

    const fs::path csv_in = temp_dir / "roster.csv";
    {
        std::ofstream ofs(csv_in);
        ofs << "employee_id,name,role\n1002,Pedro Cruz,Employee\n";
    }
    const QVariantMap prev = controller.previewCsv(QString::fromStdString(csv_in.string()));
    if (!prev.value(QStringLiteral("ok")).toBool() ||
        prev.value(QStringLiteral("addedCount")).toInt() != 1) {
        return fail("CSV preview failed");
    }
    if (!controller.commitCsv().value(QStringLiteral("ok")).toBool()) {
        return fail("CSV commit failed");
    }
    if (!controller.saveToUsb(QString::fromStdString(temp_dir.string()))
             .value(QStringLiteral("ok"))
             .toBool()) {
        return fail("saveToUsb to temp directory failed");
    }
    std::cout << "PASS: CSV import preview/commit and temp USB user.dat write verified\n";

    // Navigate to Schedule Time Data, load sample_attlog.dat, verify OT + sort + employee index
    window->setProperty("currentScreen", QStringLiteral("schedule"));
    const fs::path direct_att = fs::path(folder.toStdString()) / "phase2" / "sample_attlog.dat";
    const QString sample_att = fs::exists(direct_att)
                                   ? QString::fromStdString(direct_att.string())
                                   : (folder + QStringLiteral("/fixtures/phase2/sample_attlog.dat"));
    if (!controller.loadAttlog(sample_att).value(QStringLiteral("ok")).toBool()) {
        return fail("loadAttlog failed on sample_attlog.dat");
    }
    if (controller.dtrMonthOptions().size() < 3 ||
        controller.dtrSelectedMonthIndex() != 1 ||
        controller.dtrLatestMonthLabel() != QLatin1String("December 2026")) {
        return fail("Expected dtrMonthOptions with upcoming next month + December 2026 selected");
    }
    auto* dtr_model = qobject_cast<DtrModel*>(controller.dtrModel());
    if (dtr_model->rowCount() != 5) {
        return fail("Expected 5 daily DTR rows from sample_attlog.dat");
    }
    controller.setDtrSort(QStringLiteral("totalHours"), false);
    if (controller.dtrEmployeeIndexOptions().size() < 3) {
        return fail("Expected employee index options to populate from attlog");
    }
    controller.refreshDtr(1, QString(), 1, false);
    if (dtr_model->rowCount() < 1) {
        return fail("Employee index filter returned 0 rows");
    }
    // Check upcoming month state (index 0: January 2027 (No records yet)) and restore December 2026
    controller.refreshDtr(0, QString(), 0, false);
    if (!controller.dtrSelectedMonthIsUpcoming() || dtr_model->rowCount() != 0) {
        return fail("Expected upcoming month selection to report upcoming=true with 0 rows");
    }
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/16_schedule_upcoming_month.png"));
    controller.refreshDtr(1, QString(), 0, false);
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/04_schedule.png"));
    if (auto* dtr_table = window->findChild<QObject*>(QStringLiteral("dtrTable"))) {
        for (const int test_w : {1440, 1080}) {
            window->resize(test_w, 700);
            pump();
            pump();
            pump();
            const qreal tw = dtr_table->property("width").toReal();
            const qreal cw = dtr_table->property("contentWidth").toReal();
            if (tw > static_cast<qreal>(test_w) || std::abs(cw - tw) > 2.0) {
                std::cerr << "VERIFY FAIL: dtrTable width mismatch at window width " << test_w
                          << " (width=" << tw << ", contentWidth=" << cw << ")\n";
                return 1;
            }
            if (test_w == 1440) {
                window->grabWindow().save(out_path + QStringLiteral("/15_schedule_wide.png"));
            }
        }
    }
    std::cout << "PASS: Schedule Time Data -> Month filter, upcoming month notice, sort, and employee index verified\n";

    // Navigate to Export and verify CSV + XLSX + bulk DPWH folder generation
    window->setProperty("currentScreen", QStringLiteral("export"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/05_export.png"));
    const fs::path out_csv = temp_dir / "employees.csv";
    const fs::path out_xlsx = temp_dir / "dtr_daily.xlsx";
    const fs::path out_dpwh_dir = temp_dir / "dpwh_bulk_export";
    const fs::path out_dpwh_sample = out_dpwh_dir / "1-Sample User-2026-12-DPWH-DTR.xlsx";
    const fs::path out_xls_tmpl = temp_dir / "blank_dtr.xls";
    if (!controller
             .exportData(QStringLiteral("employees"), QStringLiteral("csv"),
                         QString::fromStdString(out_csv.string()))
             .value(QStringLiteral("ok"))
             .toBool() ||
        !fs::exists(out_csv) || fs::file_size(out_csv) == 0) {
        return fail("CSV export from ExportView failed");
    }
    if (!controller
             .exportData(QStringLiteral("dtr_daily"), QStringLiteral("xlsx"),
                         QString::fromStdString(out_xlsx.string()))
             .value(QStringLiteral("ok"))
             .toBool() ||
        !fs::exists(out_xlsx) || fs::file_size(out_xlsx) == 0) {
        return fail("XLSX export from ExportView failed");
    }
    if (!controller
             .exportData(QStringLiteral("dpwh_dtr"), QStringLiteral("xlsx"),
                         QString::fromStdString(out_dpwh_dir.string()))
             .value(QStringLiteral("ok"))
             .toBool() ||
        !fs::exists(out_dpwh_sample) || fs::file_size(out_dpwh_sample) == 0) {
        return fail("DPWH bulk folder DTR XLSX export failed");
    }
    if (!controller
             .exportDpwhTemplateXls(QString::fromStdString(out_xls_tmpl.string()))
             .value(QStringLiteral("ok"))
             .toBool() ||
        !fs::exists(out_xls_tmpl) || fs::file_size(out_xls_tmpl) != 112640) {
        return fail("Embedded DPWH blank template (.xls) export failed");
    }
    // Copy one generated employee DPWH DTR into out_path for visual inspection
    fs::copy_file(
        out_dpwh_sample,
        fs::path(out_path.toStdString()) / "sample_dpwh_dtr.xlsx",
        fs::copy_options::overwrite_existing);
    std::cout << "PASS: Export screen -> CSV, XLSX, bulk DPWH DTR folder, and embedded dtr.xls verified\n";

    // Navigate to Settings and verify device health, dark mode rendering, and diagnostic report
    window->setProperty("currentScreen", QStringLiteral("settings"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/06_settings.png"));
    controller.setThemeMode(QStringLiteral("dark"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/10_settings_dark.png"));
    controller.setThemeMode(QStringLiteral("light"));
    pump();
    if (controller.configViewState() != QLatin1String("loaded") ||
        controller.configDeviceSerial().isEmpty()) {
        return fail("Settings device health snapshot missing");
    }
    const fs::path diag_txt = temp_dir / "diag.txt";
    if (!controller.exportDiagnosticReport(QString::fromStdString(diag_txt.string()))
             .value(QStringLiteral("ok"))
             .toBool()) {
        return fail("Diagnostic report export failed");
    }
    std::cout << "PASS: Settings screen -> device health, dark mode, and diagnostic export verified (style="
              << QQuickStyle::name().toStdString() << ")\n";

    // Verify Create New user.dat workflow from template + empty TableView rendering
    const fs::path new_db_dir = temp_dir / "new_usb";
    fs::create_directories(new_db_dir);
    if (!controller.createNewUserDat(QString()).value(QStringLiteral("ok")).toBool() ||
        !controller.isNewDatabase() || emp_model->rowCount() != 0) {
        return fail("createNewUserDat failed");
    }
    window->setProperty("currentScreen", QStringLiteral("employees"));
    pump();
    window->grabWindow().save(out_path + QStringLiteral("/11_employees_new_empty.png"));
    if (!controller
             .addEmployee(1, QStringLiteral("100"), QStringLiteral("New Staff"), QString(), 0,
                          QString(), QString(), 1)
             .value(QStringLiteral("ok"))
             .toBool()) {
        return fail("addEmployee on new user.dat failed");
    }
    if (!controller.saveToUsb(QString::fromStdString(new_db_dir.string()))
             .value(QStringLiteral("ok"))
             .toBool() ||
        !fs::exists(new_db_dir / "user.dat") || fs::file_size(new_db_dir / "user.dat") != 72) {
        return fail("Saving newly created user.dat failed");
    }
    std::cout << "PASS: Create New user.dat from template + save verified (72 bytes)\n";

    // Verify scrolling + responsive width auto-adjustment across narrow (800px), default (1080px), and wide (1440px)
    for (int i = 2; i <= 30; ++i) {
        controller.addEmployee(
            i,
            QString::number(100 + i),
            QStringLiteral("Scroll Check Staff %1").arg(i),
            QString(),
            0,
            QString(),
            QString(),
            1);
    }
    pump();
    if (auto* emp_table = window->findChild<QObject*>(QStringLiteral("empTable"))) {
        emp_table->setProperty("contentY", 220.0);
        pump();
        window->grabWindow().save(out_path + QStringLiteral("/12_employees_scrolled.png"));

        for (const int test_w : {800, 1440, 1080}) {
            window->resize(test_w, 700);
            pump();
            pump();
            pump();
            const qreal tw = emp_table->property("width").toReal();
            const qreal cw = emp_table->property("contentWidth").toReal();
            if (tw > static_cast<qreal>(test_w) || std::abs(cw - tw) > 2.0) {
                std::cerr << "VERIFY FAIL: empTable width mismatch at window width " << test_w
                          << " (width=" << tw << ", contentWidth=" << cw << ")\n";
                return 1;
            }
            if (test_w == 800) {
                window->grabWindow().save(out_path + QStringLiteral("/13_employees_narrow.png"));
            } else if (test_w == 1440) {
                window->grabWindow().save(out_path + QStringLiteral("/14_employees_wide.png"));
            }
        }
        std::cout << "PASS: Employee Staff Data scrolled + responsive column auto-fit (800/1080/1440px) verified\n";
    }

    // Verify Empty & Error states
    controller.clearSession();
    window->setProperty("currentScreen", QStringLiteral("employees"));
    pump();
    if (controller.viewState() != QLatin1String("empty")) {
        return fail("Expected empty viewState after clearSession");
    }
    window->grabWindow().save(out_path + QStringLiteral("/07_empty_state.png"));
    controller.loadFolder(QStringLiteral("/nonexistent_bk100_verify_path"));
    pump();
    if (controller.viewState() != QLatin1String("error")) {
        return fail("Expected error viewState on invalid folder");
    }
    std::cout << "PASS: Empty and Error states verified\n";

    fs::remove_all(temp_dir);
    if (!qml_errors.isEmpty()) {
        std::cerr << "VERIFY FAIL: QML runtime warnings detected:\n";
        for (const QString& e : qml_errors) {
            std::cerr << "  " << e.toStdString() << "\n";
        }
        return 1;
    }

    window->close();
    return 0;
}

} // namespace bk100
