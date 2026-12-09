import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    property string selectedDataset: "employees"
    property string selectedFormat: appController.defaultExportFormat === "xlsx" ? "xlsx" : "csv"
    property string exportResultMessage: ""
    property string exportResultSeverity: "ready"

    signal openEmployees()
    signal openSchedule()

    readonly property bool isDpwhOfficial: selectedDataset === "dpwh_dtr"
    readonly property bool isAttendanceDataset: selectedDataset !== "employees"
    readonly property bool datasetReady: selectedDataset === "employees"
                                         ? appController.viewState === "loaded"
                                         : (appController.dtrViewState === "loaded" && !appController.dtrSelectedMonthIsUpcoming)

    function suggestedFilename() {
        const ext = selectedFormat === "xlsx" ? "xlsx" : "csv"
        if (selectedDataset === "employees") {
            return "bk100_employees." + ext
        }
        if (selectedDataset === "dtr_daily") {
            return "bk100_schedule_daily." + ext
        }
        return "bk100_schedule_raw." + ext
    }

    function syncMonthCombo() {
        if (exportMonthCombo.currentIndex !== appController.dtrSelectedMonthIndex
                && appController.dtrSelectedMonthIndex >= 0
                && appController.dtrSelectedMonthIndex < appController.dtrMonthOptions.length) {
            exportMonthCombo.currentIndex = appController.dtrSelectedMonthIndex
        }
    }

    Component.onCompleted: syncMonthCombo()

    Connections {
        target: appController
        function onSettingsChanged() {
            root.selectedFormat = appController.defaultExportFormat === "xlsx" ? "xlsx" : "csv"
        }
        function onDtrChanged() {
            root.syncMonthCombo()
        }
    }

    function runExportPicker() {
        if (isDpwhOfficial) {
            const folderPath = appController.pickFolder(
                qsTr("Select Folder for DPWH DTR Files"),
                ""
            )
            if (folderPath.length === 0) {
                return
            }
            const res = appController.exportData("dpwh_dtr", "xlsx", folderPath)
            exportResultSeverity = res.ok ? "ready" : "error"
            exportResultMessage = res.message || ""
            return
        }

        const useXlsx = selectedFormat === "xlsx"
        const filter = useXlsx
                       ? qsTr("Excel Workbook (*.xlsx);;All files (*)")
                       : qsTr("CSV File (*.csv);;All files (*)")
        const path = appController.pickSaveFile(
            qsTr("Save Exported File"),
            suggestedFilename(),
            filter
        )
        if (path.length === 0) {
            return
        }
        const res = appController.exportData(selectedDataset, selectedFormat, path)
        exportResultSeverity = res.ok ? "ready" : "error"
        exportResultMessage = res.message || ""
    }

    function saveBlankDpwhTemplate() {
        const path = appController.pickSaveFile(
            qsTr("Save Blank DPWH DTR Template"),
            "dtr.xls",
            qsTr("Excel 97-2003 Workbook (*.xls);;All files (*)")
        )
        if (path.length === 0) {
            return
        }
        const res = appController.exportDpwhTemplateXls(path)
        exportResultSeverity = res.ok ? "ready" : "error"
        exportResultMessage = res.message || ""
    }

    ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            width: Math.min(parent.width - 48, 720)
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 16

            Item { implicitHeight: 8; Accessible.ignored: true }

            Label {
                text: qsTr("Export Data")
                font.pointSize: TypeScale.heading
                font.weight: Font.Medium
            }

            // Step 1: Choose Dataset
            GroupBox {
                padding: 14
                title: qsTr("1. Choose Data to Export")
                font.pointSize: TypeScale.body
                Layout.fillWidth: true

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 10

                    RowLayout {
                        Layout.fillWidth: true
                        RadioButton {
                            checked: root.selectedDataset === "employees"
                            text: appController.viewState === "loaded"
                                  ? qsTr("Employee Staff Data (%1 employees)").arg(appController.employeeCount)
                                  : qsTr("Employee Staff Data (no USB loaded)")
                            font.pointSize: TypeScale.body
                            onToggled: if (checked) root.selectedDataset = "employees"
                        }
                        Item { Layout.fillWidth: true; Accessible.ignored: true }
                        Button {
                            visible: appController.viewState !== "loaded"
                            text: qsTr("Open Employees")
                            font.pointSize: TypeScale.caption
                            onClicked: root.openEmployees()
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        RadioButton {
                            checked: root.selectedDataset === "dpwh_dtr"
                            text: appController.dtrViewState === "loaded"
                                  ? qsTr("DPWH Official Daily Time Record (1 .xlsx file per employee, saved to a folder)")
                                  : qsTr("DPWH Official Daily Time Record (no log loaded)")
                            font.pointSize: TypeScale.body
                            onToggled: if (checked) root.selectedDataset = "dpwh_dtr"
                        }
                        Item { Layout.fillWidth: true; Accessible.ignored: true }
                        Button {
                            visible: appController.dtrViewState !== "loaded"
                            text: qsTr("Load Log")
                            font.pointSize: TypeScale.caption
                            onClicked: root.openSchedule()
                        }
                    }

                    RadioButton {
                        checked: root.selectedDataset === "dtr_daily"
                        text: appController.dtrViewState === "loaded"
                              ? qsTr("Schedule Time Data - Daily Summary (%1 rows, includes OT IN/OUT)").arg(appController.dtrModel.count)
                              : qsTr("Schedule Time Data - Daily Summary (no log loaded)")
                        font.pointSize: TypeScale.body
                        onToggled: if (checked) root.selectedDataset = "dtr_daily"
                    }

                    RadioButton {
                        checked: root.selectedDataset === "dtr_raw"
                        text: appController.dtrViewState === "loaded"
                              ? qsTr("Schedule Time Data - Raw Punches (%1 total punches)").arg(appController.dtrTotalPunches)
                              : qsTr("Schedule Time Data - Raw Punches (no log loaded)")
                        font.pointSize: TypeScale.body
                        onToggled: if (checked) root.selectedDataset = "dtr_raw"
                    }

                    RowLayout {
                        visible: root.isAttendanceDataset && appController.dtrViewState === "loaded"
                        spacing: 10
                        Layout.fillWidth: true

                        Label {
                            text: qsTr("Attendance Month:")
                            font.pointSize: TypeScale.body
                        }

                        ComboBox {
                            id: exportMonthCombo
                            objectName: "exportMonthCombo"
                            font.pointSize: TypeScale.body
                            model: appController.dtrMonthOptions
                            popup.y: exportMonthCombo.height
                            popup.height: Math.min(
                                exportMonthCombo.popup.contentItem
                                ? exportMonthCombo.popup.contentItem.implicitHeight + exportMonthCombo.popup.topPadding + exportMonthCombo.popup.bottomPadding
                                : 240,
                                Math.min(260, Math.max(120, root.height - 160))
                            )
                            Layout.preferredWidth: 250
                            Accessible.name: qsTr("Attendance Month for Export")
                            onActivated: appController.selectDtrMonth(currentIndex)
                        }

                        Item { Accessible.ignored: true; Layout.fillWidth: true }
                    }
                }
            }

            // Step 2: Choose Format
            GroupBox {
                padding: 14
                title: qsTr("2. Choose File Format")
                font.pointSize: TypeScale.body
                Layout.fillWidth: true

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 10

                    RadioButton {
                        enabled: !root.isDpwhOfficial
                        checked: !root.isDpwhOfficial && root.selectedFormat === "csv"
                        text: qsTr("Comma-Separated Values (.csv)")
                        font.pointSize: TypeScale.body
                        onToggled: if (checked) root.selectedFormat = "csv"
                    }

                    RadioButton {
                        checked: root.isDpwhOfficial || root.selectedFormat === "xlsx"
                        text: root.isDpwhOfficial
                              ? qsTr("Excel Workbook (.xlsx, saved as EmployeeID-Name-YYYY-MM-DPWH-DTR.xlsx)")
                              : qsTr("Excel Workbook (.xlsx)")
                        font.pointSize: TypeScale.body
                        onToggled: if (checked) root.selectedFormat = "xlsx"
                    }
                }
            }

            StatusBanner {
                visible: root.exportResultMessage.length > 0
                severity: root.exportResultSeverity
                message: root.exportResultMessage
                dismissible: true
                Layout.fillWidth: true
                onDismissed: root.exportResultMessage = ""
            }

            RowLayout {
                spacing: 10
                Layout.fillWidth: true

                Button {
                    text: qsTr("Save Blank DPWH Template (.xls)...")
                    icon.name: "document-save"
                    font.pointSize: TypeScale.caption
                    onClicked: root.saveBlankDpwhTemplate()
                }

                Item { Layout.fillWidth: true; Accessible.ignored: true }

                Button {
                    highlighted: true
                    enabled: root.datasetReady
                    text: root.isDpwhOfficial
                          ? qsTr("Select Folder & Export DPWH DTRs...")
                          : (root.selectedFormat === "xlsx"
                             ? qsTr("Export Excel (.xlsx)...")
                             : qsTr("Export CSV (.csv)..."))
                    icon.name: "document-save-as"
                    font.pointSize: TypeScale.body
                    onClicked: root.runExportPicker()
                }
            }

            Label {
                visible: !root.datasetReady
                text: (root.isAttendanceDataset && appController.dtrViewState === "loaded" && appController.dtrSelectedMonthIsUpcoming)
                      ? qsTr("No attendance records exist for %1 yet. Choose a month with records above or load a newer attendance file.").arg(appController.dtrSelectedMonthLabel)
                      : qsTr("Load the selected dataset first before exporting.")
                font.pointSize: TypeScale.caption
                color: root.palette.placeholderText
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }

            Item { implicitHeight: 8; Accessible.ignored: true }
        }
    }
}
