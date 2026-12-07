import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    signal openExportRequested()

    property string sortKey: "date"
    property bool sortAsc: true

    function applyFilters() {
        appController.refreshDtr(
            fromDateField.text,
            toDateField.text,
            searchField.text,
            empIndexCombo.currentIndex,
            issuesOnlyCheck.checked
        )
    }

    function toggleSort(columnKey) {
        if (sortKey === columnKey) {
            sortAsc = !sortAsc
        } else {
            sortKey = columnKey
            sortAsc = true
        }
        const sortKeys = ["date", "employeeId", "employeeName", "amIn", "otAmIn", "otPmIn", "totalHours", "status"]
        const idx = sortKeys.indexOf(sortKey)
        if (idx >= 0) {
            sortCombo.currentIndex = idx
        }
        appController.setDtrSort(sortKey, sortAsc)
    }

    function openAttlogPicker() {
        const path = appController.pickOpenFile(
            qsTr("Open BK100 Pro Attendance Log"),
            qsTr("Attendance logs (*.dat *.txt);;All files (*)"),
            appController.folderPath
        )
        if (path.length > 0) {
            appController.loadAttlog(path)
            fromDateField.text = ""
            toDateField.text = ""
            searchField.text = ""
            empIndexCombo.currentIndex = 0
            issuesOnlyCheck.checked = false
        }
    }

    // Empty / Error states (R-27)
    EmptyErrorState {
        anchors.fill: parent
        visible: appController.dtrViewState !== "loaded"
        isError: appController.dtrViewState === "error"
        title: appController.dtrViewState === "error"
               ? qsTr("Could not read attendance log")
               : qsTr("No attendance log loaded")
        description: appController.dtrViewState === "error"
                     ? appController.dtrErrorMessage
                     : qsTr("Open a downloaded BK100 Pro attendance file (*_attlog.dat) to view Time IN/OUT and Overtime IN/OUT records.")
        actionLabel: qsTr("Load Attendance File...")
        onPrimaryClicked: root.openAttlogPicker()
    }

    // Loaded Schedule Time Data Workspace
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 12
        visible: appController.dtrViewState === "loaded"

        // Top controls & Employee Index bar (2 compact rows to avoid horizontal clipping)
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 8

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Button {
                    text: qsTr("Load Attendance File...")
                    icon.name: "document-open"
                    font.pointSize: TypeScale.body
                    onClicked: root.openAttlogPicker()
                }

                Label {
                    text: qsTr("Employee Index:")
                    font.pointSize: TypeScale.caption
                }

                ComboBox {
                    id: empIndexCombo
                    Layout.preferredWidth: 210
                    font.pointSize: TypeScale.body
                    model: appController.dtrEmployeeIndexOptions
                    onActivated: root.applyFilters()
                }

                TextField {
                    id: searchField
                    Layout.fillWidth: true
                    Layout.minimumWidth: 140
                    placeholderText: qsTr("Search by ID or Name")
                    font.pointSize: TypeScale.body
                    onTextChanged: root.applyFilters()
                }

                CheckBox {
                    id: issuesOnlyCheck
                    text: qsTr("Issues only")
                    font.pointSize: TypeScale.body
                    onToggled: root.applyFilters()
                }

                Button {
                    highlighted: true
                    text: qsTr("Export...")
                    icon.name: "document-save-as"
                    font.pointSize: TypeScale.body
                    onClicked: root.openExportRequested()
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 8

                Label {
                    text: qsTr("From:")
                    font.pointSize: TypeScale.caption
                }

                TextField {
                    id: fromDateField
                    Layout.preferredWidth: 112
                    placeholderText: appController.dtrMinDate.length > 0 ? appController.dtrMinDate : qsTr("YYYY-MM-DD")
                    font.pointSize: TypeScale.caption
                    onEditingFinished: root.applyFilters()
                }

                Label {
                    text: qsTr("To:")
                    font.pointSize: TypeScale.caption
                }

                TextField {
                    id: toDateField
                    Layout.preferredWidth: 112
                    placeholderText: appController.dtrMaxDate.length > 0 ? appController.dtrMaxDate : qsTr("YYYY-MM-DD")
                    font.pointSize: TypeScale.caption
                    onEditingFinished: root.applyFilters()
                }

                Item { Layout.fillWidth: true; Accessible.ignored: true }

                Label {
                    text: qsTr("Sort:")
                    font.pointSize: TypeScale.caption
                }

                ComboBox {
                    id: sortCombo
                    Layout.preferredWidth: 145
                    font.pointSize: TypeScale.caption
                    model: [
                        qsTr("Date"),
                        qsTr("Employee ID"),
                        qsTr("Employee Name"),
                        qsTr("AM In"),
                        qsTr("OT AM In"),
                        qsTr("OT PM In"),
                        qsTr("Total Hours"),
                        qsTr("Status")
                    ]
                    onActivated: {
                        const keys = ["date", "employeeId", "employeeName", "amIn", "otAmIn", "otPmIn", "totalHours", "status"]
                        root.sortKey = keys[currentIndex] || "date"
                        appController.setDtrSort(root.sortKey, root.sortAsc)
                    }
                }

                Button {
                    text: root.sortAsc ? qsTr("Ascending") : qsTr("Descending")
                    font.pointSize: TypeScale.caption
                    onClicked: {
                        root.sortAsc = !root.sortAsc
                        appController.setDtrSort(root.sortKey, root.sortAsc)
                    }
                }
            }
        }

        // Inline issue banner when punch anomalies exist
        StatusBanner {
            Layout.fillWidth: true
            visible: appController.dtrIssueCount > 0
            severity: "warning"
            message: qsTr("%1 punch issue(s) detected (missing IN/OUT, duplicate taps, or unmapped IDs). Toggle 'Issues only' to review them.")
                     .arg(appController.dtrIssueCount)
            actionLabel: issuesOnlyCheck.checked ? qsTr("Show All") : qsTr("Show Issues Only")
            onActionClicked: {
                issuesOnlyCheck.checked = !issuesOnlyCheck.checked
                root.applyFilters()
            }
        }

        // Native Qt 6 TableView + HorizontalHeaderView
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: root.palette.base
            border.color: root.palette.mid
            border.width: 1

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 1
                spacing: 0

                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: Math.max(28, dtrHeader.implicitHeight)
                    color: root.palette.mid

                    HorizontalHeaderView {
                        id: dtrHeader
                        anchors.fill: parent
                        syncView: dtrTable
                        clip: true
                        resizableColumns: true
                        columnSpacing: 1
                        delegate: HorizontalHeaderViewDelegate {
                            id: dtrHeaderCell
                            required property int index

                            TapHandler {
                                onTapped: root.toggleSort(appController.dtrModel.columnKeyFor(dtrHeaderCell.index))
                            }
                        }
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: 1
                    color: root.palette.mid
                    Accessible.ignored: true
                }

                Item {
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Rectangle {
                        visible: dtrTable.rows > 0
                        x: -dtrTable.contentX
                        y: -dtrTable.contentY
                        width: Math.min(parent.width, dtrTable.contentWidth)
                        height: Math.min(parent.height, dtrTable.contentHeight)
                        color: root.palette.midlight
                    }

                    TableView {
                        id: dtrTable
                        anchors.fill: parent
                        clip: true
                        alternatingRows: true
                        columnSpacing: 1
                        rowSpacing: 1
                        resizableColumns: true
                        boundsBehavior: Flickable.StopAtBounds
                        activeFocusOnTab: true
                        model: appController.dtrModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Schedule Time Data Table")

                        columnWidthProvider: function(col) {
                            const explicitW = dtrTable.explicitColumnWidth(col)
                            if (explicitW >= 0) {
                                return Math.max(48, explicitW)
                            }
                            const avail = Math.max(1020, dtrTable.width - 12)
                            const fixedTotal = 88 + 54 + 68 * 8 + 56 + 146
                            if (col === 0) return 88
                            if (col === 1) return 54
                            if (col === 2) return Math.max(120, avail - fixedTotal)
                            if (col >= 3 && col <= 10) return 68
                            if (col === 11) return 56
                            return 146
                        }

                        onWidthChanged: forceLayout()

                        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                        ScrollBar.horizontal: ScrollBar { policy: ScrollBar.AsNeeded }

                        delegate: TableViewDelegate {
                            required property bool hasIssue

                            implicitHeight: 28
                            leftPadding: 6
                            rightPadding: 6
                            font.pointSize: TypeScale.caption
                            palette.buttonText: (column === 12 && hasIssue)
                                                ? Theme.warningFg
                                                : root.palette.text
                        }
                    }

                    Label {
                        anchors.centerIn: parent
                        visible: appController.dtrModel.count === 0
                        text: qsTr("No schedule rows match your current filter.")
                        font.pointSize: TypeScale.body
                        color: root.palette.placeholderText
                    }
                }
            }
        }
    }
}
