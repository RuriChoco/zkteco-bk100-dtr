import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    property string sortKey: "date"
    property bool sortAsc: true

    signal openExportRequested()

    function applyFilters() {
        appController.refreshDtr(
            monthCombo.currentIndex,
            searchField.text,
            empIndexCombo.currentIndex,
            issuesOnlyCheck.checked
        )
    }

    function syncMonthCombo() {
        if (monthCombo.currentIndex !== appController.dtrSelectedMonthIndex
                && appController.dtrSelectedMonthIndex >= 0
                && appController.dtrSelectedMonthIndex < appController.dtrMonthOptions.length) {
            monthCombo.currentIndex = appController.dtrSelectedMonthIndex
        }
    }

    Component.onCompleted: syncMonthCombo()

    Connections {
        target: appController
        function onDtrChanged() {
            root.syncMonthCombo()
        }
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

    function computeDtrColumnWidth(col) {
        const minTotal = 992
        const usable = Math.max(minTotal, Math.floor(dtrTable.width) - 12)
        const extra = usable - minTotal
        const wDate = 84 + Math.min(20, Math.floor(extra * 0.04))
        const wId = 52 + Math.min(26, Math.floor(extra * 0.05))
        const wRegTime = 64 + Math.min(16, Math.floor(extra * 0.03))
        const wOtTime = 68 + Math.min(16, Math.floor(extra * 0.03))
        const wHours = 58 + Math.min(20, Math.floor(extra * 0.04))
        const usedByFixed = wDate + wId + (wRegTime * 4) + (wOtTime * 4) + wHours
        const remForNameAndStatus = usable - usedByFixed
        const extraForStatus = Math.max(0, remForNameAndStatus - 120 - 150)
        const wStatus = 150 + Math.min(180, Math.round(extraForStatus * 0.45))
        const wName = Math.max(120, usable - usedByFixed - wStatus)

        if (col === 0) return wDate
        if (col === 1) return wId
        if (col === 2) return wName
        if (col >= 3 && col <= 6) return wRegTime
        if (col >= 7 && col <= 10) return wOtTime
        if (col === 11) return wHours
        return wStatus
    }

    function syncDtrTableLayout() {
        if (dtrTable.width <= 0) {
            return
        }
        dtrTable.forceLayout()
        dtrHeader.forceLayout()
        const maxX = Math.max(0, dtrTable.contentWidth - dtrTable.width)
        if (dtrTable.contentX > maxX || dtrTable.contentX < 0) {
            dtrTable.contentX = Math.max(0, Math.min(dtrTable.contentX, maxX))
        }
    }

    function openAttlogPicker() {
        const path = appController.pickOpenFile(
            qsTr("Open BK100 Pro Attendance Log"),
            qsTr("Attendance logs (*.dat *.txt);;All files (*)"),
            appController.folderPath
        )
        if (path.length > 0) {
            appController.loadAttlog(path)
            searchField.clear()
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

        // Top controls & Employee Index bar (responsive wrapping to avoid horizontal clipping)
        ColumnLayout {
            spacing: 8
            Layout.fillWidth: true

            GridLayout {
                id: filterBarGrid
                readonly property bool compact:
                    (leftFilterRow.implicitWidth + rightFilterRow.implicitWidth + 44) > root.width

                columns: compact ? 1 : 2
                columnSpacing: 8
                rowSpacing: 8
                Layout.fillWidth: true

                RowLayout {
                    id: leftFilterRow
                    spacing: 8
                    Layout.fillWidth: filterBarGrid.compact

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
                        font.pointSize: TypeScale.body
                        model: appController.dtrEmployeeIndexOptions
                        popup.y: empIndexCombo.height
                        popup.height: Math.min(
                            empIndexCombo.popup.contentItem
                            ? empIndexCombo.popup.contentItem.implicitHeight + empIndexCombo.popup.topPadding + empIndexCombo.popup.bottomPadding
                            : 240,
                            Math.min(260, Math.max(120, root.height - 160))
                        )
                        Layout.preferredWidth: 200
                        onActivated: root.applyFilters()
                    }
                }

                RowLayout {
                    id: rightFilterRow
                    spacing: 8
                    Layout.fillWidth: true

                    TextField {
                        id: searchField
                        placeholderText: qsTr("Search by ID or Name")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                        Layout.minimumWidth: 140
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
            }

            RowLayout {
                spacing: 8
                Layout.fillWidth: true

                Label {
                    text: qsTr("Month:")
                    font.pointSize: TypeScale.caption
                }

                ComboBox {
                    id: monthCombo
                    objectName: "monthCombo"
                    font.pointSize: TypeScale.body
                    model: appController.dtrMonthOptions
                    popup.y: monthCombo.height
                    popup.height: Math.min(
                        monthCombo.popup.contentItem
                        ? monthCombo.popup.contentItem.implicitHeight + monthCombo.popup.topPadding + monthCombo.popup.bottomPadding
                        : 240,
                        Math.min(260, Math.max(120, root.height - 160))
                    )
                    Layout.preferredWidth: 240
                    Accessible.name: qsTr("Attendance Month Filter")
                    onActivated: root.applyFilters()
                }

                Item { Accessible.ignored: true; Layout.fillWidth: true }

                Label {
                    text: qsTr("Sort:")
                    font.pointSize: TypeScale.caption
                }

                ComboBox {
                    id: sortCombo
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
                    Layout.preferredWidth: 145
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
            visible: appController.dtrIssueCount > 0
            severity: "warning"
            message: qsTr("%1 punch issue(s) detected (missing IN/OUT, duplicate taps, or unmapped IDs). Toggle 'Issues only' to review them.")
                     .arg(appController.dtrIssueCount)
            actionLabel: issuesOnlyCheck.checked ? qsTr("Show All") : qsTr("Show Issues Only")
            Layout.fillWidth: true
            onActionClicked: {
                issuesOnlyCheck.checked = !issuesOnlyCheck.checked
                root.applyFilters()
            }
        }

        // Native Qt 6 TableView + HorizontalHeaderView
        Rectangle {
            color: root.palette.base
            border.color: root.palette.mid
            border.width: 1
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 1
                spacing: 0

                Rectangle {
                    implicitHeight: Math.max(28, dtrHeader.implicitHeight)
                    color: root.palette.mid
                    Layout.fillWidth: true

                    HorizontalHeaderView {
                        id: dtrHeader
                        anchors.fill: parent
                        syncView: dtrTable
                        clip: true
                        interactive: false
                        resizableColumns: false
                        boundsBehavior: Flickable.StopAtBounds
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
                    implicitHeight: 1
                    color: root.palette.mid
                    Layout.fillWidth: true
                    Accessible.ignored: true
                }

                Item {
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    // Gridline canvas bounded to the visible populated cell region inside the viewport
                    Rectangle {
                        visible: dtrTable.rows > 0
                        x: Math.max(0, dtrTable.originX - dtrTable.contentX)
                        y: Math.max(0, dtrTable.originY - dtrTable.contentY)
                        width: Math.max(
                            0,
                            Math.min(parent.width, dtrTable.originX + dtrTable.contentWidth - dtrTable.contentX) - x
                        )
                        height: Math.max(
                            0,
                            Math.min(parent.height, dtrTable.originY + dtrTable.contentHeight - dtrTable.contentY) - y
                        )
                        color: root.palette.midlight
                        Accessible.ignored: true
                    }

                    TableView {
                        id: dtrTable
                        objectName: "dtrTable"
                        anchors.fill: parent
                        clip: true
                        alternatingRows: true
                        columnSpacing: 1
                        rowSpacing: 1
                        resizableColumns: false
                        flickableDirection: dtrTable.contentWidth > dtrTable.width
                                            ? Flickable.AutoFlickIfNeeded
                                            : Flickable.VerticalFlick
                        boundsBehavior: Flickable.StopAtBounds
                        activeFocusOnTab: true
                        model: appController.dtrModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Schedule Time Data Table")

                        columnWidthProvider: function(col) {
                            return root.computeDtrColumnWidth(col)
                        }

                        Component.onCompleted: Qt.callLater(root.syncDtrTableLayout)
                        onWidthChanged: Qt.callLater(root.syncDtrTableLayout)
                        onVisibleChanged: if (visible) Qt.callLater(root.syncDtrTableLayout)
                        onRowsChanged: Qt.callLater(root.syncDtrTableLayout)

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

                    ColumnLayout {
                        anchors.centerIn: parent
                        width: Math.min(parent.width - 48, 520)
                        visible: appController.dtrSelectedMonthIsUpcoming
                        spacing: 10

                        Label {
                            text: qsTr("No attendance records for %1 yet").arg(appController.dtrSelectedMonthLabel)
                            font.pointSize: TypeScale.heading
                            font.weight: Font.Medium
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }

                        Label {
                            text: qsTr("Load a newer attendance file from your BK100 Pro USB drive once %1 punches are recorded. This software supports every month in your log.").arg(appController.dtrSelectedMonthLabel)
                            font.pointSize: TypeScale.body
                            color: root.palette.placeholderText
                            horizontalAlignment: Text.AlignHCenter
                            wrapMode: Text.WordWrap
                            Layout.fillWidth: true
                        }

                        RowLayout {
                            spacing: 10
                            Layout.alignment: Qt.AlignHCenter

                            Button {
                                highlighted: true
                                text: qsTr("Load Attendance File...")
                                icon.name: "document-open"
                                font.pointSize: TypeScale.body
                                onClicked: root.openAttlogPicker()
                            }

                            Button {
                                visible: appController.dtrLatestMonthLabel.length > 0
                                text: qsTr("View %1").arg(appController.dtrLatestMonthLabel)
                                font.pointSize: TypeScale.body
                                onClicked: appController.selectDtrMonth(1)
                            }
                        }
                    }

                    Label {
                        anchors.centerIn: parent
                        visible: !appController.dtrSelectedMonthIsUpcoming && appController.dtrModel.count === 0
                        text: qsTr("No schedule rows match your current filter.")
                        font.pointSize: TypeScale.body
                        color: root.palette.placeholderText
                    }
                }
            }
        }
    }
}
