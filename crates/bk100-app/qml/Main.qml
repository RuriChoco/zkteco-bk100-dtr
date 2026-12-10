import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "components"
import "screens"

ApplicationWindow {
    id: root

    // Active screen: "home" | "employees" | "schedule" | "export" | "settings"
    property string currentScreen: "home"
    property bool forceExitConfirmed: false

    readonly property var screenTitleMap: ({
        "home": qsTr("Home"),
        "employees": qsTr("Employee Staff Data"),
        "schedule": qsTr("Schedule Time Data"),
        "export": qsTr("Export"),
        "settings": qsTr("Settings")
    })
    readonly property var screenIndexMap: ({
        "home": 0,
        "employees": 1,
        "schedule": 2,
        "export": 3,
        "settings": 4
    })

    visible: true
    width: 1080
    height: 700
    minimumWidth: 800
    minimumHeight: 540
    title: appController.isDirty
           ? qsTr("ZKTeco BK100Pro for DPWH R-IX (Unsaved Changes)")
           : qsTr("ZKTeco BK100Pro for DPWH R-IX")

    Binding { target: Theme; property: "dark"; value: appController.isDark }
    Binding { target: Theme; property: "reducedMotion"; value: appController.reducedMotion }
    Binding { target: Theme; property: "monoFamily"; value: appController.monoFontFamily }

    function requestExit() {
        if (appController.isDirty && !forceExitConfirmed) {
            exitConfirmDialog.open()
            return
        }
        Qt.quit()
    }

    onClosing: function(close) {
        if (appController.isDirty && !forceExitConfirmed) {
            close.accepted = false
            exitConfirmDialog.open()
        }
    }

    Shortcut {
        sequence: "Ctrl+Q"
        onActivated: root.requestExit()
    }

    Shortcut {
        sequence: "Ctrl+O"
        onActivated: usbDialogLoader.active = true
    }

    Shortcut {
        sequence: "F5"
        onActivated: appController.reloadFolder()
    }

    Shortcut {
        sequence: "Escape"
        enabled: root.currentScreen !== "home"
                 && !usbDialogLoader.active
                 && !exitConfirmDialog.visible
                 && !(root.currentScreen === "employees" && appController.employeeModel.selectedCount > 0)
        onActivated: root.currentScreen = "home"
    }

    header: UsbSourceBar {
        screenTitle: root.screenTitleMap[root.currentScreen] ?? qsTr("Home")
        showBackButton: root.currentScreen !== "home"
        folderDisplay: appController.folderDisplay
        onBackRequested: root.currentScreen = "home"
        onSelectUsbRequested: usbDialogLoader.active = true
        onRefreshRequested: appController.reloadFolder()
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        StatusBanner {
            Layout.fillWidth: true
            Layout.margins: 10
            visible: appController.statusNotice.length > 0
            severity: appController.statusNoticeSeverity
            message: appController.statusNotice
            dismissible: true
            onDismissed: appController.clearStatusNotice()
        }

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: root.screenIndexMap[root.currentScreen] ?? 0

            HomeView {
                onOpenEmployees: root.currentScreen = "employees"
                onOpenSchedule: root.currentScreen = "schedule"
                onOpenExport: root.currentScreen = "export"
                onOpenSettings: root.currentScreen = "settings"
                onSelectUsbRequested: usbDialogLoader.active = true
                onCreateNewUserDatRequested: {
                    appController.createNewUserDat("")
                    root.currentScreen = "employees"
                }
                onExitRequested: root.requestExit()
            }

            EmployeesView {
                onSelectUsbRequested: usbDialogLoader.active = true
            }

            ScheduleView {
                onOpenExportRequested: root.currentScreen = "export"
            }

            ExportView {
                onOpenEmployees: root.currentScreen = "employees"
                onOpenSchedule: root.currentScreen = "schedule"
            }

            SettingsView {
                onSelectUsbRequested: usbDialogLoader.active = true
            }
        }

        StatusFooterBar {
            Layout.fillWidth: true
            visible: (root.currentScreen === "employees"
                      && appController.viewState === "loaded"
                      && appController.summaryText.length > 0)
                     || (root.currentScreen === "schedule"
                         && appController.dtrViewState === "loaded"
                         && appController.dtrSummaryText.length > 0)
            summaryText: root.currentScreen === "employees"
                         ? appController.summaryText
                         : (root.currentScreen === "schedule" ? appController.dtrSummaryText : "")
            detailText: (root.currentScreen === "employees"
                         && appController.employeeModel.count !== appController.employeeCount)
                        ? qsTr("Showing %1 of %2")
                          .arg(appController.employeeModel.count)
                          .arg(appController.employeeCount)
                        : ""
        }
    }

    Loader {
        id: usbDialogLoader
        objectName: "usbDialogLoader"
        active: false
        source: "dialogs/UsbDialog.qml"

        onLoaded: {
            if (status === Loader.Ready && item) {
                item.open()
            }
        }

        Connections {
            target: usbDialogLoader.item
            ignoreUnknownSignals: true
            function onFolderSelected(folderPath) {
                appController.loadFolder(folderPath)
            }
            function onCreateNewRequested(targetFolder) {
                appController.createNewUserDat(targetFolder)
                root.currentScreen = "employees"
            }
            function onClosed() {
                usbDialogLoader.active = false
            }
        }
    }

    Dialog {
        id: exitConfirmDialog
        parent: Overlay.overlay
        title: qsTr("Unsaved Changes")
        modal: true
        anchors.centerIn: parent
        width: 420
        closePolicy: Popup.CloseOnEscape
        standardButtons: Dialog.Yes | Dialog.No

        contentItem: Label {
            text: qsTr("You have unsaved employee changes that have not been written to the USB drive yet. Exit anyway?")
            font.pointSize: TypeScale.body
            wrapMode: Text.WordWrap
        }

        onAccepted: {
            root.forceExitConfirmed = true
            Qt.quit()
        }
    }
}
