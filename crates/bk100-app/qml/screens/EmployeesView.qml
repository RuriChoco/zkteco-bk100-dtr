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
    readonly property int colIdWidth: 110
    readonly property int colRoleWidth: 120
    readonly property int colBioWidth: 160
    readonly property int colStatusWidth: 140
    readonly property int colSpacing: 10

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
            empDialogLoader.initPriv = selectedEmployee.privilege
            empDialogLoader.initPass = selectedEmployee.password
            empDialogLoader.initCard = selectedEmployee.card > 0 ? String(selectedEmployee.card) : ""
            empDialogLoader.initGroup = selectedEmployee.group
        } else {
            empDialogLoader.isEditMode = false
            empDialogLoader.targetUid = appController.nextSafeUid
            empDialogLoader.initUserId = appController.suggestedUserId
            empDialogLoader.initName = ""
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

        // Action strip
        RowLayout {
            Layout.fillWidth: true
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
                text: qsTr("Import CSV...")
                icon.name: "document-open"
                font.pointSize: TypeScale.body
                onClicked: csvDialogLoader.active = true
            }

            TextField {
                id: searchField
                Layout.fillWidth: true
                Layout.minimumWidth: 160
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
                    empList.positionViewAtIndex(idx, ListView.Center)
                    root.syncSelectedEmployee()
                }
            }
        }

        // Employee Table
        Frame {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                spacing: 4

                // Sortable column header row (left-aligned to match data rows)
                RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: 6
                    Layout.rightMargin: 16
                    spacing: root.colSpacing

                    ItemDelegate {
                        leftPadding: 0
                        rightPadding: 0
                        Layout.preferredWidth: root.colIdWidth
                        text: root.sortKey === "userId"
                              ? qsTr("Employee ID %1").arg(root.sortAsc ? "^" : "v")
                              : qsTr("Employee ID")
                        font.pointSize: TypeScale.caption
                        font.weight: Font.Medium
                        onClicked: root.toggleSort("userId")
                    }
                    ItemDelegate {
                        leftPadding: 0
                        rightPadding: 0
                        Layout.fillWidth: true
                        text: root.sortKey === "name"
                              ? qsTr("Employee Name %1").arg(root.sortAsc ? "^" : "v")
                              : qsTr("Employee Name")
                        font.pointSize: TypeScale.caption
                        font.weight: Font.Medium
                        onClicked: root.toggleSort("name")
                    }
                    ItemDelegate {
                        leftPadding: 0
                        rightPadding: 0
                        Layout.preferredWidth: root.colRoleWidth
                        text: root.sortKey === "roleLabel"
                              ? qsTr("Role %1").arg(root.sortAsc ? "^" : "v")
                              : qsTr("Role")
                        font.pointSize: TypeScale.caption
                        font.weight: Font.Medium
                        onClicked: root.toggleSort("roleLabel")
                    }
                    ItemDelegate {
                        leftPadding: 0
                        rightPadding: 0
                        Layout.preferredWidth: root.colBioWidth
                        text: root.sortKey === "biometrics"
                              ? qsTr("Biometrics %1").arg(root.sortAsc ? "^" : "v")
                              : qsTr("Biometrics")
                        font.pointSize: TypeScale.caption
                        font.weight: Font.Medium
                        onClicked: root.toggleSort("biometrics")
                    }
                    ItemDelegate {
                        leftPadding: 0
                        rightPadding: 0
                        Layout.preferredWidth: root.colStatusWidth
                        text: root.sortKey === "status"
                              ? qsTr("Status %1").arg(root.sortAsc ? "^" : "v")
                              : qsTr("Status")
                        font.pointSize: TypeScale.caption
                        font.weight: Font.Medium
                        onClicked: root.toggleSort("status")
                    }
                }

                MenuSeparator { Layout.fillWidth: true; Accessible.ignored: true }

                Item {
                    Layout.fillWidth: true
                    Layout.fillHeight: true

                    Label {
                        anchors.centerIn: parent
                        visible: empList.count === 0
                        text: searchField.text.trim().length > 0
                              ? qsTr("No employees match your search.")
                              : qsTr("No employee records yet. Click Add Employee or Import CSV to populate this user.dat file.")
                        font.pointSize: TypeScale.body
                        color: root.palette.placeholderText
                    }

                    ListView {
                        id: empList
                        anchors.fill: parent
                        visible: count > 0
                        clip: true
                        reuseItems: true
                        keyNavigationEnabled: true
                        activeFocusOnTab: true
                        currentIndex: appController.employeeModel.activeIndex
                        model: appController.employeeModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Employee Staff Table")

                        ScrollBar.vertical: ScrollBar {}

                        delegate: ItemDelegate {
                            id: rowDelegate

                            required property int index
                            required property int uid
                            required property string userId
                            required property string name
                            required property string roleLabel
                            required property string biometrics
                            required property string status
                            required property bool hasError
                            required property bool hasWarning
                            required property bool isSelected

                            width: ListView.view.width
                            leftPadding: 6
                            rightPadding: 16
                            highlighted: isSelected

                            MouseArea {
                                anchors.fill: parent
                                acceptedButtons: Qt.LeftButton | Qt.RightButton
                                onClicked: function(mouse) {
                                    empList.forceActiveFocus()
                                    if (mouse.button === Qt.RightButton) {
                                        appController.employeeModel.ensureRowSelected(rowDelegate.index)
                                        rowContextMenu.popup()
                                    } else if (mouse.modifiers & Qt.ShiftModifier) {
                                        appController.employeeModel.selectRange(rowDelegate.index)
                                    } else if (mouse.modifiers & Qt.ControlModifier) {
                                        appController.employeeModel.toggleSelect(rowDelegate.index)
                                    } else {
                                        appController.employeeModel.selectSingle(rowDelegate.index)
                                    }
                                    root.syncSelectedEmployee()
                                }
                                onDoubleClicked: function(mouse) {
                                    if (mouse.button === Qt.LeftButton) {
                                        appController.employeeModel.selectSingle(rowDelegate.index)
                                        root.openEmployeeModal(true)
                                    }
                                }
                            }

                            contentItem: RowLayout {
                                spacing: root.colSpacing

                                Label {
                                    Layout.preferredWidth: root.colIdWidth
                                    text: userId
                                    font.pointSize: TypeScale.body
                                    color: rowDelegate.highlighted
                                           ? root.palette.highlightedText
                                           : root.palette.windowText
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.fillWidth: true
                                    text: name.length > 0 ? name : qsTr("(No name set)")
                                    font.pointSize: TypeScale.body
                                    color: rowDelegate.highlighted
                                           ? root.palette.highlightedText
                                           : root.palette.windowText
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colRoleWidth
                                    text: roleLabel
                                    font.pointSize: TypeScale.body
                                    color: rowDelegate.highlighted
                                           ? root.palette.highlightedText
                                           : root.palette.windowText
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colBioWidth
                                    text: biometrics
                                    font.pointSize: TypeScale.body
                                    color: rowDelegate.highlighted
                                           ? root.palette.highlightedText
                                           : root.palette.windowText
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colStatusWidth
                                    text: status
                                    font.pointSize: TypeScale.body
                                    color: rowDelegate.highlighted
                                           ? root.palette.highlightedText
                                           : (hasError
                                              ? Theme.errorFg
                                              : (hasWarning ? Theme.warningFg : root.palette.windowText))
                                    elide: Text.ElideRight
                                }
                            }
                        }
                    }
                }

                // Compact multi-selection status footer when multiple rows are selected
                RowLayout {
                    Layout.fillWidth: true
                    Layout.leftMargin: 6
                    Layout.rightMargin: 6
                    visible: root.selectedCount > 1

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
            onTriggered: root.openEmployeeModal(false)
        }

        MenuItem {
            enabled: root.selectedCount === 1
            text: qsTr("Edit Employee")
            icon.name: "document-properties"
            onTriggered: root.openEmployeeModal(true)
        }

        MenuItem {
            enabled: root.selectedCount > 0
            text: root.selectedCount > 1
                  ? qsTr("Remove Selected (%1)").arg(root.selectedCount)
                  : qsTr("Remove Employee")
            icon.name: "list-remove"
            onTriggered: root.requestRemoveSelected()
        }

        MenuSeparator {}

        MenuItem {
            enabled: appController.employeeModel.count > 0
            text: qsTr("Select All")
            icon.name: "edit-select-all"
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
            function onSubmitted(uid, userId, name, privilege, password, cardStr, group) {
                if (empDialogLoader.isEditMode) {
                    appController.editEmployee(uid, userId, name, privilege, password, cardStr, group)
                } else {
                    appController.addEmployee(uid, userId, name, privilege, password, cardStr, group)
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
