import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme
import "../components"

Item {
    id: root

    signal selectUsbRequested()

    property int selectedIndex: -1
    property var selectedEmployee: null
    property bool showTechnicalDrawer: false
    property string sortKey: "userId"
    property bool sortAsc: true

    readonly property int colIdWidth: 110
    readonly property int colRoleWidth: 120
    readonly property int colBioWidth: 160
    readonly property int colStatusWidth: 140
    readonly property int colSpacing: 10

    function syncSelectedEmployee() {
        if (selectedIndex >= 0 && selectedIndex < appController.employeeModel.count) {
            selectedEmployee = appController.employeeModel.rowAt(selectedIndex)
        } else {
            selectedEmployee = null
        }
    }

    function openEmployeeModal(isEdit) {
        if (isEdit) {
            syncSelectedEmployee()
            if (!selectedEmployee) {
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
        syncSelectedEmployee()
        if (!selectedEmployee) {
            return
        }
        if (selectedEmployee.hasBiometrics) {
            removeConfirmDialog.targetUid = selectedEmployee.uid
            removeConfirmDialog.targetName = selectedEmployee.name
            removeConfirmDialog.targetBio = selectedEmployee.biometrics
            removeConfirmDialog.open()
        } else {
            appController.removeEmployee(selectedEmployee.uid)
            selectedIndex = -1
            syncSelectedEmployee()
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
            if (root.selectedIndex >= appController.employeeModel.count) {
                root.selectedIndex = -1
            }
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
                     : qsTr("Plug in your BK100 Pro USB flash drive and click Select USB Drive to manage employee records.")
        actionLabel: qsTr("Select USB Drive...")
        secondaryLabel: appController.viewState === "error" ? qsTr("Retry") : ""
        onPrimaryClicked: root.selectUsbRequested()
        onSecondaryClicked: appController.reloadFolder()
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
                enabled: root.selectedEmployee !== null
                text: qsTr("Edit")
                icon.name: "document-properties"
                font.pointSize: TypeScale.body
                onClicked: root.openEmployeeModal(true)
            }

            Button {
                enabled: root.selectedEmployee !== null
                text: qsTr("Remove")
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
                    root.selectedIndex = -1
                    root.syncSelectedEmployee()
                }
            }

            Button {
                checkable: true
                checked: root.showTechnicalDrawer
                text: qsTr("Technical Details")
                icon.name: "dialog-information"
                font.pointSize: TypeScale.body
                onToggled: root.showTechnicalDrawer = checked
            }

            Button {
                highlighted: true
                enabled: appController.canSave
                text: qsTr("Save to USB Drive")
                icon.name: "document-save"
                font.pointSize: TypeScale.body
                onClicked: appController.saveToUsb("")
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
                    root.selectedIndex = idx
                    empList.currentIndex = idx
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
                        text: qsTr("No employees match your search.")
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
                        currentIndex: root.selectedIndex
                        model: appController.employeeModel
                        Accessible.role: Accessible.Table
                        Accessible.name: qsTr("Employee Staff Table")

                        ScrollBar.vertical: ScrollBar {}

                        delegate: ItemDelegate {
                            required property int index
                            required property int uid
                            required property string userId
                            required property string name
                            required property string roleLabel
                            required property string biometrics
                            required property string status
                            required property bool hasError
                            required property bool hasWarning

                            width: ListView.view.width
                            leftPadding: 6
                            rightPadding: 16
                            highlighted: ListView.isCurrentItem
                            onClicked: {
                                root.selectedIndex = index
                                empList.currentIndex = index
                                root.syncSelectedEmployee()
                            }
                            onDoubleClicked: {
                                root.selectedIndex = index
                                empList.currentIndex = index
                                root.openEmployeeModal(true)
                            }

                            contentItem: RowLayout {
                                spacing: root.colSpacing

                                Label {
                                    Layout.preferredWidth: root.colIdWidth
                                    text: userId
                                    font.pointSize: TypeScale.body
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.fillWidth: true
                                    text: name.length > 0 ? name : qsTr("(No name set)")
                                    font.pointSize: TypeScale.body
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colRoleWidth
                                    text: roleLabel
                                    font.pointSize: TypeScale.body
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colBioWidth
                                    text: biometrics
                                    font.pointSize: TypeScale.body
                                    elide: Text.ElideRight
                                }
                                Label {
                                    Layout.preferredWidth: root.colStatusWidth
                                    text: status
                                    font.pointSize: TypeScale.body
                                    color: hasError
                                           ? Theme.errorFg
                                           : (hasWarning ? Theme.warningFg : root.palette.windowText)
                                    elide: Text.ElideRight
                                }
                            }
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
                root.selectedIndex = -1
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

        property int targetUid: 0
        property string targetName: ""
        property string targetBio: ""

        title: qsTr("Remove Enrolled Employee?")
        modal: true
        anchors.centerIn: parent
        width: 440
        closePolicy: Popup.CloseOnEscape
        standardButtons: Dialog.Yes | Dialog.No

        contentItem: Label {
            text: qsTr("%1 has enrolled biometrics (%2) stored on the BK100 Pro. Removing this employee will unlink those templates. You can still Undo before saving to USB.")
                  .arg(removeConfirmDialog.targetName.length > 0 ? removeConfirmDialog.targetName : qsTr("This employee"))
                  .arg(removeConfirmDialog.targetBio)
            font.pointSize: TypeScale.body
            wrapMode: Text.WordWrap
        }

        onAccepted: {
            appController.removeEmployee(targetUid)
            root.selectedIndex = -1
            root.syncSelectedEmployee()
        }
    }
}
