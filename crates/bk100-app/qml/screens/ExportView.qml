import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    signal openEmployees()
    signal openSchedule()

    property string selectedDataset: "employees"
    property string selectedFormat: appController.defaultExportFormat === "xlsx" ? "xlsx" : "csv"
    property string exportResultMessage: ""
    property string exportResultSeverity: "ready"

    readonly property bool isDpwhOfficial: selectedDataset === "dpwh_dtr"
    readonly property bool datasetReady: selectedDataset === "employees"
                                         ? appController.viewState === "loaded"
                                         : appController.dtrViewState === "loaded"

    function suggestedFilename() {
        if (selectedDataset === "dpwh_dtr") {
            return "dpwh_official_dtr.xlsx"
        }
        const ext = selectedFormat === "xlsx" ? "xlsx" : "csv"
        if (selectedDataset === "employees") {
            return "bk100_employees." + ext
        }
        if (selectedDataset === "dtr_daily") {
            return "bk100_schedule_daily." + ext
        }
        return "bk100_schedule_raw." + ext
    }

    Connections {
        target: appController
        function onSettingsChanged() {
            root.selectedFormat = appController.defaultExportFormat === "xlsx" ? "xlsx" : "csv"
        }
    }

    function runExportPicker() {
        const useXlsx = isDpwhOfficial || selectedFormat === "xlsx"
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
        const fmt = isDpwhOfficial ? "xlsx" : selectedFormat
        const res = appController.exportData(selectedDataset, fmt, path)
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
                Layout.fillWidth: true
                padding: 14
                title: qsTr("1. Choose Data to Export")
                font.pointSize: TypeScale.body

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
                                  ? qsTr("DPWH Official Daily Time Record (.xlsx, 1 sheet per employee)")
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
                }
            }

            // Step 2: Choose Format
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("2. Choose File Format")
                font.pointSize: TypeScale.body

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
                              ? qsTr("Excel Workbook (.xlsx, DPWH 1st DEO compliant layout with seal & undertime)")
                              : qsTr("Excel Workbook (.xlsx)")
                        font.pointSize: TypeScale.body
                        onToggled: if (checked) root.selectedFormat = "xlsx"
                    }
                }
            }

            StatusBanner {
                Layout.fillWidth: true
                visible: root.exportResultMessage.length > 0
                severity: root.exportResultSeverity
                message: root.exportResultMessage
                dismissible: true
                onDismissed: root.exportResultMessage = ""
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 10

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
                          ? qsTr("Generate DPWH DTR (.xlsx)...")
                          : (root.selectedFormat === "xlsx"
                             ? qsTr("Export Excel (.xlsx)...")
                             : qsTr("Export CSV (.csv)..."))
                    icon.name: "document-save-as"
                    font.pointSize: TypeScale.body
                    onClicked: root.runExportPicker()
                }
            }

            Label {
                Layout.fillWidth: true
                visible: !root.datasetReady
                text: qsTr("Load the selected dataset first before exporting.")
                font.pointSize: TypeScale.caption
                color: root.palette.placeholderText
            }

            Item { implicitHeight: 8; Accessible.ignored: true }
        }
    }
}
