import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    signal selectUsbRequested()

    property var selectedEmployee: null
    property bool showTechnicalDrawer: false
    property string sortKey: "userId"
    property bool sortAsc: true

    readonly property int selectedCount: appController.employeeModel.selectedCount

    function syncSelectedEmployee() {
        if (appController.employeeModel.selectedCount > 0) {
            const row = appController.employeeModel.firstSelectedRow()
            selectedEmployee = (row && row.uid !== undefined) ? row : null
        } else {
            selectedEmployee = null
        }
    }

    function openEmployeeModal(isEdit) {
        if (isEdit) {
            syncSelectedEmployee()
            if (!selectedEmployee || appController.employeeModel.selectedCount !== 1) {
                return
            }
            empDialogLoader.isEditMode = true
            empDialogLoader.targetUid = selectedEmployee.uid
            empDialogLoader.initUserId = selectedEmployee.userId
            empDialogLoader.initName = selectedEmployee.name
            empDialogLoader.initFullLegalName = selectedEmployee.fullLegalName || ""
            empDialogLoader.initPriv = selectedEmployee.privilege
            empDialogLoader.initPass = selectedEmployee.password
            empDialogLoader.initCard = selectedEmployee.card > 0 ? String(selectedEmployee.card) : ""
            empDialogLoader.initGroup = selectedEmployee.group
        } else {
            empDialogLoader.isEditMode = false
            empDialogLoader.targetUid = appController.nextSafeUid
            empDialogLoader.initUserId = appController.suggestedUserId
            empDialogLoader.initName = ""
            empDialogLoader.initFullLegalName = ""
            empDialogLoader.initPriv = 0
            empDialogLoader.initPass = ""
            empDialogLoader.initCard = ""
            empDialogLoader.initGroup = 1
        }
        empDialogLoader.active = true
    }

    function requestRemoveSelected() {
        const uids = appController.employeeModel.selectedUids()
        if (!uids || uids.length === 0) {
            return
        }
        const bioCount = appController.employeeModel.selectedBiometricCount()
        if (bioCount > 0) {
            syncSelectedEmployee()
            removeConfirmDialog.targetUids = uids
            removeConfirmDialog.totalSelected = uids.length
            removeConfirmDialog.biometricSelected = bioCount
            removeConfirmDialog.singleName = (uids.length === 1 && selectedEmployee)
                                             ? selectedEmployee.name
                                             : ""
            removeConfirmDialog.singleBio = (uids.length === 1 && selectedEmployee)
                                            ? selectedEmployee.biometrics
                                            : ""
            removeConfirmDialog.open()
        } else {
            if (uids.length === 1) {
                appController.removeEmployee(uids[0])
            } else {
                appController.removeEmployees(uids)
            }
            appController.employeeModel.clearSelection()
            syncSelectedEmployee()
        }
    }

    function saveEmployeeDatabase() {
        if (appController.folderPath.length === 0) {
            const dest = appController.pickFolder(
                qsTr("Select USB Drive Root to Save New user.dat"),
                ""
            )
            if (dest.length > 0) {
                appController.saveToUsb(dest)
            }
        } else {
            appController.saveToUsb("")
        }
    }

    function exportEmployeesCsv() {
        const path = appController.pickSaveFile(
            qsTr("Export Employees to CSV"),
            "bk100_employees.csv",
            qsTr("CSV File (*.csv);;All files (*)")
        )
        if (path.length > 0) {
            appController.exportData("employees", "csv", path)
        }
    }

    function exportCsvTemplateFile() {
        const path = appController.pickSaveFile(
            qsTr("Save CSV Roster Template"),
            "employee_template.csv",
            qsTr("CSV File (*.csv);;All files (*)")
        )
        if (path.length > 0) {
            appController.exportCsvTemplate(path)
        }
    }

    function toggleSort(columnKey) {
        if (sortKey === columnKey) {
            sortAsc = !sortAsc
        } else {
            sortKey = columnKey
            sortAsc = true
        }
        appController.setEmployeeSort(sortKey, sortAsc)
        syncSelectedEmployee()
    }

    function computeEmployeeColumnWidth(col) {
        const usable = Math.max(580, Math.floor(empTable.width) - 5)
        const w0 = Math.max(88, Math.min(130, Math.round(usable * 0.10)))
        const w1 = Math.max(130, Math.min(240, Math.round(usable * 0.21)))
        const w3 = Math.max(92, Math.min(135, Math.round(usable * 0.11)))
        const w4 = Math.max(125, Math.min(190, Math.round(usable * 0.16)))
        const w5 = Math.max(115, Math.min(220, Math.round(usable * 0.15)))
        const w2 = Math.max(150, usable - w0 - w1 - w3 - w4 - w5)
        if (col === 0) return w0
        if (col === 1) return w1
        if (col === 2) return w2
        if (col === 3) return w3
        if (col === 4) return w4
        return w5
    }

    function syncEmployeeTableLayout() {
        if (empTable.width <= 0) {
            return
        }
        empTable.contentX = 0
        empTable.forceLayout()
        empHeader.forceLayout()
    }

    Shortcut {
        sequence: "Ctrl+N"
        enabled: root.visible && appController.viewState === "loaded"
        onActivated: root.openEmployeeModal(false)
    }

    Shortcut {
        sequence: "Ctrl+Z"
        enabled: root.visible && appController.canUndo
        onActivated: {
            appController.undo()
            root.syncSelectedEmployee()
        }
    }

    Shortcut {
        sequence: "Ctrl+A"
        enabled: root.visible && appController.viewState === "loaded" && !searchField.activeFocus
        onActivated: {
            appController.employeeModel.selectAll()
            root.syncSelectedEmployee()
        }
    }

    Shortcut {
        sequence: "Delete"
        enabled: root.visible
                 && appController.viewState === "loaded"
                 && !searchField.activeFocus
                 && root.selectedCount > 0
        onActivated: root.requestRemoveSelected()
    }

    Shortcut {
        sequence: "Escape"
        enabled: root.visible && appController.viewState === "loaded" && root.selectedCount > 0
        onActivated: {
            appController.employeeModel.clearSelection()
            root.syncSelectedEmployee()
        }
    }

    Shortcut {
        sequence: "Ctrl+D"
        enabled: root.visible && appController.viewState === "loaded"
        onActivated: root.showTechnicalDrawer = !root.showTechnicalDrawer
    }

    Shortcut {
        sequence: "Ctrl+F"
        enabled: root.visible && appController.viewState === "loaded"
        onActivated: searchField.forceActiveFocus()
    }

    Connections {
        target: appController
        function onSessionChanged() {
            root.syncSelectedEmployee()
        }
    }

    Connections {
        target: appController.employeeModel
        function onSelectionChanged() {
            root.syncSelectedEmployee()
        }
    }

    // Empty / Error states (R-27)
    EmptyErrorState {
        anchors.fill: parent
        visible: appController.viewState !== "loaded"
        isError: appController.viewState === "error"
        title: appController.viewState === "error"
               ? qsTr("Could not read USB drive")
               : qsTr("No USB drive loaded")
        description: appController.viewState === "error"
                     ? appController.errorMessage
                     : qsTr("Plug in your BK100 Pro USB flash drive and click Select USB Drive, or start a brand-new user.dat file from the BK100 Pro template.")
        actionLabel: qsTr("Select USB Drive...")
        secondaryLabel: appController.viewState === "error"
                        ? qsTr("Retry")
                        : qsTr("Create New user.dat")
        onPrimaryClicked: root.selectUsbRequested()
        onSecondaryClicked: {
            if (appController.viewState === "error") {
                appController.reloadFolder()
            } else {
                appController.createNewUserDat("")
            }
        }
    }

    // Loaded Employee Workspace
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 12
        visible: appController.viewState === "loaded"

        // Responsive action strip: automatically wraps to two rows whenever buttons exceed window width
        // (adapts across Fusion, Windows FluentWinUI3, and OS Large Fonts without hardcoded pixel thresholds)
        GridLayout {
            id: actionBarGrid
            readonly property bool compact:
                (leftActionsRow.implicitWidth + rightActionsRow.implicitWidth + 44) > root.width

            Layout.fillWidth: true
            columns: compact ? 1 : 2
            columnSpacing: 8
            rowSpacing: 8

            RowLayout {
                id: leftActionsRow
                Layout.fillWidth: actionBarGrid.compact
                spacing: 8

                Button {
                    text: qsTr("Add Employee")
                    icon.name: "list-add"
                    font.pointSize: TypeScale.body
                    onClicked: root.openEmployeeModal(false)
                }

                Button {
                    enabled: root.selectedCount === 1
                    text: qsTr("Edit")
                    icon.name: "document-properties"
                    font.pointSize: TypeScale.body
                    onClicked: root.openEmployeeModal(true)
                }

                Button {
                    enabled: root.selectedCount > 0
                    text: root.selectedCount > 1
                          ? qsTr("Remove (%1)").arg(root.selectedCount)
                          : qsTr("Remove")
                    icon.name: "list-remove"
                    font.pointSize: TypeScale.body
                    onClicked: root.requestRemoveSelected()
                }

                Button {
                    enabled: appController.canUndo
                    text: qsTr("Undo")
                    icon.name: "edit-undo"
                    font.pointSize: TypeScale.body
                    onClicked: {
                        appController.undo()
                        root.syncSelectedEmployee()
                    }
                }

                Button {
                    id: csvMenuButton
                    text: qsTr("CSV ▾")
                    icon.name: "document-open"
                    font.pointSize: TypeScale.body
                    down: csvMenu.opened
                    Accessible.name: qsTr("CSV Import and Export Menu")
                    onClicked: {
                        if (csvMenu.opened) {
                            csvMenu.close()
                        } else {
                            csvMenu.popup(csvMenuButton, 0, csvMenuButton.height)
                        }
                    }

                    Menu {
                        id: csvMenu

                        MenuItem {
                            text: qsTr("Import CSV...")
                            icon.name: "document-open"
                            icon.color: highlighted || down ? palette.highlightedText : palette.text
                            onTriggered: csvDialogLoader.active = true
                        }

                        MenuItem {
                            enabled: appController.employeeCount > 0
                            text: qsTr("Export CSV...")
                            icon.name: "document-save-as"
                            icon.color: highlighted || down ? palette.highlightedText : palette.text
                            onTriggered: root.exportEmployeesCsv()
                        }

                        MenuSeparator {}

                        MenuItem {
                            text: qsTr("Save CSV Template...")
                            icon.name: "document-new"
                            icon.color: highlighted || down ? palette.highlightedText : palette.text
                            onTriggered: root.exportCsvTemplateFile()
                        }
                    }
                }
            }

            RowLayout {
                id: rightActionsRow
                Layout.fillWidth: true
                spacing: 8

                TextField {
                    id: searchField
                    Layout.fillWidth: true
                    Layout.minimumWidth: 140
                    placeholderText: qsTr("Search by ID or Name")
                    font.pointSize: TypeScale.body
                    onTextChanged: {
                        appController.setEmployeeSearch(text)
                        root.syncSelectedEmployee()
                    }
                }

                Button {
                    checkable: true
                    checked: root.showTechnicalDrawer
                    text: qsTr("Technical Details")
                    icon.name: "help-about"
                    font.pointSize: TypeScale.body
                    onToggled: root.showTechnicalDrawer = checked
                }

                Button {
                    highlighted: true
                    enabled: appController.canSave
                    text: qsTr("Save to USB Drive")
                    icon.name: "document-save"
                    font.pointSize: TypeScale.body
                    onClicked: root.saveEmployeeDatabase()
                }
            }
        }

        // Inline conflict banner (visible only when errors or warnings exist)
        StatusBanner {
            Layout.fillWidth: true
            visible: (appController.errorCount + appController.warningCount) > 0
            severity: appController.errorCount > 0 ? "error" : "warning"
            message: qsTr("%1 conflict(s) found in employee records. Fix errors before saving to USB.")
                     .arg(appController.errorCount + appController.warningCount)
            actionLabel: qsTr("Jump to Problem")
            onActionClicked: {
                const uid = appController.findingModel.firstProblemUid()
                const idx = appController.employeeModel.indexOfUid(uid)
                if (idx >= 0) {
                    appController.employeeModel.selectSingle(idx)
                    empTable.positionViewAtRow(idx, TableView.AlignVCenter)
                    root.syncSelectedEmployee()
                }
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
                    implicitHeight: Math.max(28, empHeader.implicitHeight)
                    color: root.palette.mid

                    HorizontalHeaderView {
                        id: empHeader
                        anchors.fill: parent
                        syncView: empTable
                        clip: true
                        interactive: false
                        resizableColumns: false
                        boundsBehavior: Flickable.StopAtBounds
                        columnSpacing: 1
                        delegate: HorizontalHeaderViewDelegate {
                            id: headerCell
                            required property int index

                            TapHandler {
                                onTapped: root.toggleSort(appController.employeeModel.columnKeyFor(headerCell.index))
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

                    // Gridline canvas bounded to the visible populated cell region inside the viewport
                    Rectangle {
                        visible: empTable.rows > 0
                        x: Math.max(0, empTable.originX - empTable.contentX)
                        y: Math.max(0, empTable.originY - empTable.contentY)
                        width: Math.max(
                            0,
                            Math.min(parent.width, empTable.originX + empTable.contentWidth - empTable.contentX) - x
                        )
                        height: Math.max(
                            0,
                            Math.min(parent.height, empTable.originY + empTable.contentHeight - empTable.contentY) - y
                        )
                        color: root.palette.midlight
                        Accessible.ignored: true
                    }

                    TableView {
                        id: empTable
                        objectName: "empTable"
                        anchors.fill: parent
                        clip: true
                        alternatingRows: true
                        columnSpacing: 1
                        rowSpacing: 1
                        resizableColumns: false
                        flickableDirection: Flickable.VerticalFlick
                        boundsBehavior: Flickable.StopAtBounds
                        activeFocusOnTab: true
                        model: appController.employeeModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Employee Staff Table")

                        columnWidthProvider: function(col) {
                            return root.computeEmployeeColumnWidth(col)
                        }

                        Component.onCompleted: Qt.callLater(root.syncEmployeeTableLayout)
                        onWidthChanged: Qt.callLater(root.syncEmployeeTableLayout)
                        onVisibleChanged: if (visible) Qt.callLater(root.syncEmployeeTableLayout)
                        onRowsChanged: Qt.callLater(root.syncEmployeeTableLayout)

                        ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
                        ScrollBar.horizontal: ScrollBar { policy: ScrollBar.AlwaysOff }

                        delegate: TableViewDelegate {
                            id: cellDelegate

                            required property bool isSelected
                            required property bool hasError
                            required property bool hasWarning

                            implicitHeight: 30
                            leftPadding: 8
                            rightPadding: 8
                            highlighted: isSelected
                            palette.buttonText: (column === 5 && !isSelected)
                                                ? (hasError
                                                   ? Theme.errorFg
                                                   : (hasWarning ? Theme.warningFg : root.palette.text))
                                                : root.palette.text

                            MouseArea {
                                anchors.fill: parent
                                acceptedButtons: Qt.LeftButton | Qt.RightButton
                                preventStealing: true
                                onClicked: function(mouse) {
                                    empTable.forceActiveFocus()
                                    if (mouse.button === Qt.RightButton) {
                                        appController.employeeModel.ensureRowSelected(cellDelegate.row)
                                        rowContextMenu.popup()
                                    } else if (mouse.modifiers & Qt.ShiftModifier) {
                                        appController.employeeModel.selectRange(cellDelegate.row)
                                    } else if (mouse.modifiers & Qt.ControlModifier) {
                                        appController.employeeModel.toggleSelect(cellDelegate.row)
                                    } else {
                                        appController.employeeModel.selectSingle(cellDelegate.row)
                                    }
                                    root.syncSelectedEmployee()
                                }
                                onDoubleClicked: function(mouse) {
                                    if (mouse.button === Qt.LeftButton) {
                                        appController.employeeModel.selectSingle(cellDelegate.row)
                                        root.openEmployeeModal(true)
                                    }
                                }
                            }
                        }
                    }

                    Label {
                        anchors.centerIn: parent
                        visible: appController.employeeModel.count === 0
                        text: searchField.text.trim().length > 0
                              ? qsTr("No employees match your search.")
                              : qsTr("No employee records yet. Click Add Employee or use the CSV menu to populate this user.dat file.")
                        font.pointSize: TypeScale.body
                        color: root.palette.placeholderText
                    }
                }

                // Compact multi-selection status footer when multiple rows are selected
                Rectangle {
                    Layout.fillWidth: true
                    implicitHeight: selFooterRow.implicitHeight + 8
                    color: root.palette.window
                    visible: root.selectedCount > 1

                    RowLayout {
                        id: selFooterRow
                        anchors.fill: parent
                        anchors.leftMargin: 8
                        anchors.rightMargin: 8

                        Label {
                            text: qsTr("%1 of %2 employees selected (Ctrl+Click, Shift+Click, Ctrl+A, or right-click for actions)")
                                  .arg(root.selectedCount)
                                  .arg(appController.employeeModel.count)
                            font.pointSize: TypeScale.caption
                            color: root.palette.placeholderText
                        }

                        Item { Layout.fillWidth: true; Accessible.ignored: true }

                        Button {
                            flat: true
                            text: qsTr("Clear Selection")
                            font.pointSize: TypeScale.caption
                            onClicked: appController.employeeModel.clearSelection()
                        }
                    }
                }
            }
        }

        // Collapsible Technical Details drawer
        TechnicalDrawer {
            Layout.fillWidth: true
            visible: root.showTechnicalDrawer
            selectedEmployee: root.selectedEmployee
        }
    }

    // Right-click context menu for Employee rows
    Menu {
        id: rowContextMenu

        MenuItem {
            text: qsTr("Add Employee")
            icon.name: "list-add"
            icon.color: highlighted || down ? palette.highlightedText : palette.text
            onTriggered: root.openEmployeeModal(false)
        }

        MenuItem {
            enabled: root.selectedCount === 1
            text: qsTr("Edit Employee")
            icon.name: "document-properties"
            icon.color: highlighted || down ? palette.highlightedText : palette.text
            onTriggered: root.openEmployeeModal(true)
        }

        MenuItem {
            enabled: root.selectedCount > 0
            text: root.selectedCount > 1
                  ? qsTr("Remove Selected (%1)").arg(root.selectedCount)
                  : qsTr("Remove Employee")
            icon.name: "list-remove"
            icon.color: highlighted || down ? palette.highlightedText : palette.text
            onTriggered: root.requestRemoveSelected()
        }

        MenuSeparator {}

        MenuItem {
            enabled: appController.employeeModel.count > 0
            text: qsTr("Select All")
            icon.name: "edit-select-all"
            icon.color: highlighted || down ? palette.highlightedText : palette.text
            onTriggered: appController.employeeModel.selectAll()
        }

        MenuItem {
            enabled: root.selectedCount > 0
            text: qsTr("Clear Selection")
            onTriggered: appController.employeeModel.clearSelection()
        }

        MenuSeparator {}

        MenuItem {
            enabled: root.selectedCount > 0
            text: root.selectedCount > 1
                  ? qsTr("Copy Employee IDs (%1)").arg(root.selectedCount)
                  : qsTr("Copy Employee ID")
            icon.name: "edit-copy"
            icon.color: highlighted || down ? palette.highlightedText : palette.text
            onTriggered: appController.copyToClipboard(appController.employeeModel.selectedUserIdsText())
        }
    }

    // Lazy Dialog Loaders
    Loader {
        id: empDialogLoader
        objectName: "empDialogLoader"
        active: false
        source: "../dialogs/EmployeeDialog.qml"

        property bool isEditMode: false
        property int targetUid: 1
        property string initUserId: ""
        property string initName: ""
        property string initFullLegalName: ""
        property int initPriv: 0
        property string initPass: ""
        property string initCard: ""
        property int initGroup: 1

        onLoaded: {
            if (status === Loader.Ready && item) {
                item.editMode = isEditMode
                item.originalUid = targetUid
                item.uidValue = targetUid
                item.initialUserId = initUserId
                item.initialName = initName
                item.initialFullLegalName = initFullLegalName
                item.initialPrivilege = initPriv
                item.initialPassword = initPass
                item.initialCard = initCard
                item.initialGroup = initGroup
                item.open()
            }
        }

        Connections {
            target: empDialogLoader.item
            ignoreUnknownSignals: true
            function onSubmitted(uid, userId, name, fullLegalName, privilege, password, cardStr, group) {
                if (empDialogLoader.isEditMode) {
                    appController.editEmployee(uid, userId, name, fullLegalName, privilege, password, cardStr, group)
                } else {
                    appController.addEmployee(uid, userId, name, fullLegalName, privilege, password, cardStr, group)
                }
            }
            function onClosed() {
                empDialogLoader.active = false
            }
        }
    }

    Loader {
        id: csvDialogLoader
        active: false
        source: "../dialogs/CsvImportDialog.qml"

        onLoaded: {
            if (status === Loader.Ready && item) {
                item.open()
            }
        }

        Connections {
            target: csvDialogLoader.item
            ignoreUnknownSignals: true
            function onImported() {
                appController.employeeModel.clearSelection()
                root.syncSelectedEmployee()
            }
            function onClosed() {
                csvDialogLoader.active = false
            }
        }
    }

    Dialog {
        id: removeConfirmDialog
        parent: Overlay.overlay

        property var targetUids: []
        property int totalSelected: 0
        property int biometricSelected: 0
        property string singleName: ""
        property string singleBio: ""

        title: totalSelected > 1
               ? qsTr("Remove %1 Selected Employees?").arg(totalSelected)
               : qsTr("Remove Enrolled Employee?")
        modal: true
        anchors.centerIn: parent
        width: 440
        closePolicy: Popup.CloseOnEscape
        standardButtons: Dialog.Yes | Dialog.No

        contentItem: Label {
            text: removeConfirmDialog.totalSelected > 1
                  ? qsTr("%1 of %2 selected employees have enrolled biometrics stored on the BK100 Pro. Removing them will unlink those templates. You can still Undo before saving to USB.")
                    .arg(removeConfirmDialog.biometricSelected)
                    .arg(removeConfirmDialog.totalSelected)
                  : qsTr("%1 has enrolled biometrics (%2) stored on the BK100 Pro. Removing this employee will unlink those templates. You can still Undo before saving to USB.")
                    .arg(removeConfirmDialog.singleName.length > 0 ? removeConfirmDialog.singleName : qsTr("This employee"))
                    .arg(removeConfirmDialog.singleBio)
            font.pointSize: TypeScale.body
            wrapMode: Text.WordWrap
        }

        onAccepted: {
            if (targetUids.length === 1) {
                appController.removeEmployee(targetUids[0])
            } else if (targetUids.length > 1) {
                appController.removeEmployees(targetUids)
            }
            appController.employeeModel.clearSelection()
            root.syncSelectedEmployee()
        }
    }
}
