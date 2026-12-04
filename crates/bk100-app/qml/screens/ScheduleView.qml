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

    readonly property int colDateWidth: 84
    readonly property int colIdWidth: 56
    readonly property int colTimeWidth: 64
    readonly property int colHoursWidth: 54
    readonly property int colStatusWidth: 130
    readonly property int colSpacing: 6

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
        const sortKeys = ["date", "employeeId", "employeeName", "amIn", "otIn", "totalHours", "status"]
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
                        qsTr("OT In"),
                        qsTr("Total Hours"),
                        qsTr("Status")
                    ]
                    onActivated: {
                        const keys = ["date", "employeeId", "employeeName", "amIn", "otIn", "totalHours", "status"]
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

        // Schedule Time Data Table
        Frame {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 4

                // Clickable sortable columns (left-aligned to match data rows)
                RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: 6
                    Layout.rightMargin: 16
                    spacing: root.colSpacing

                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colDateWidth
                        text: root.sortKey === "date" ? qsTr("Date %1").arg(root.sortAsc ? "^" : "v") : qsTr("Date")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("date")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colIdWidth
                        text: root.sortKey === "employeeId" ? qsTr("ID %1").arg(root.sortAsc ? "^" : "v") : qsTr("ID")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("employeeId")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.fillWidth: true; Layout.minimumWidth: 100
                        text: root.sortKey === "employeeName" ? qsTr("Name %1").arg(root.sortAsc ? "^" : "v") : qsTr("Name")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("employeeName")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "amIn" ? qsTr("AM In %1").arg(root.sortAsc ? "^" : "v") : qsTr("AM In")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("amIn")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "amOut" ? qsTr("AM Out %1").arg(root.sortAsc ? "^" : "v") : qsTr("AM Out")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("amOut")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "pmIn" ? qsTr("PM In %1").arg(root.sortAsc ? "^" : "v") : qsTr("PM In")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("pmIn")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "pmOut" ? qsTr("PM Out %1").arg(root.sortAsc ? "^" : "v") : qsTr("PM Out")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("pmOut")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "otIn" ? qsTr("OT In %1").arg(root.sortAsc ? "^" : "v") : qsTr("OT In")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("otIn")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colTimeWidth
                        text: root.sortKey === "otOut" ? qsTr("OT Out %1").arg(root.sortAsc ? "^" : "v") : qsTr("OT Out")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("otOut")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colHoursWidth
                        text: root.sortKey === "totalHours" ? qsTr("Hours %1").arg(root.sortAsc ? "^" : "v") : qsTr("Hours")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("totalHours")
                    }
                    ItemDelegate {
                        leftPadding: 0; rightPadding: 0; Layout.preferredWidth: root.colStatusWidth
                        text: root.sortKey === "status" ? qsTr("Status %1").arg(root.sortAsc ? "^" : "v") : qsTr("Status")
                        font.pointSize: TypeScale.caption; font.weight: Font.Medium
                        onClicked: root.toggleSort("status")
                    }
                }

                MenuSeparator { Layout.fillWidth: true; Accessible.ignored: true }

                Item {
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Label {
                        anchors.centerIn: parent
                        visible: dtrList.count === 0
                        text: qsTr("No schedule rows match your current filter.")
                        font.pointSize: TypeScale.body
                        color: root.palette.placeholderText
                    }

                    ListView {
                        id: dtrList
                        anchors.fill: parent
                        visible: count > 0
                        clip: true
                        reuseItems: true
                        keyNavigationEnabled: true
                        activeFocusOnTab: true
                        model: appController.dtrModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Schedule Time Data Table")

                        ScrollBar.vertical: ScrollBar {}

                        delegate: ItemDelegate {
                            required property string date
                            required property string employeeId
                            required property string employeeName
                            required property string amIn
                            required property string amOut
                            required property string pmIn
                            required property string pmOut
                            required property string otIn
                            required property string otOut
                            required property string totalHours
                            required property string status
                            required property bool hasIssue

                            width: ListView.view.width
                            leftPadding: 6
                            rightPadding: 16
                            contentItem: RowLayout {
                                spacing: root.colSpacing

                                Label { Layout.preferredWidth: root.colDateWidth; text: date; font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colIdWidth; text: employeeId; font.pointSize: TypeScale.caption; elide: Text.ElideRight }
                                Label { Layout.fillWidth: true; Layout.minimumWidth: 100; text: employeeName; font.pointSize: TypeScale.caption; elide: Text.ElideRight }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: amIn.length > 0 ? amIn : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: amOut.length > 0 ? amOut : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: pmIn.length > 0 ? pmIn : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: pmOut.length > 0 ? pmOut : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: otIn.length > 0 ? otIn : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colTimeWidth; text: otOut.length > 0 ? otOut : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label { Layout.preferredWidth: root.colHoursWidth; text: totalHours.length > 0 ? totalHours : qsTr("-"); font.pointSize: TypeScale.caption }
                                Label {
                                    Layout.preferredWidth: root.colStatusWidth
                                    text: status
                                    font.pointSize: TypeScale.caption
                                    color: hasIssue ? Theme.warningFg : root.palette.windowText
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
