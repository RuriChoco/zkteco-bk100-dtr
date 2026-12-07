import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Dialog {
    id: root

    property bool editMode: false
    property int originalUid: 0
    property int uidValue: 1
    property string initialUserId: ""
    property string initialName: ""
    property int initialPrivilege: 0
    property string initialPassword: ""
    property string initialCard: ""
    property int initialGroup: 1

    signal submitted(int uid, string userId, string name, int privilege, string password, string cardStr, int group)

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(540, Math.max(380, (Overlay.overlay ? Overlay.overlay.width : 800) - 48))
    padding: 18
    title: editMode ? qsTr("Edit Employee") : qsTr("Add Employee")
    modal: true
    closePolicy: Popup.CloseOnEscape

    property bool hasErrors: false
    property bool hasWarnings: false
    property string validationSummary: ""
    property bool showAdvanced: false

    readonly property var roleCodes: [0, 14]
    readonly property bool isSuperAdmin: (roleCodes[roleCombo.currentIndex] ?? 0) === 14
    readonly property int nameByteLen: appController.utf8ByteLength(nameField.text.trim())
    readonly property int passByteLen: appController.utf8ByteLength(passwordField.text.trim())
    readonly property int idByteLen: appController.utf8ByteLength(userIdField.text.trim())

    function runValidation() {
        const priv = roleCodes[roleCombo.currentIndex] ?? 0
        const res = appController.validateDraft(
            root.editMode,
            root.originalUid,
            root.uidValue,
            userIdField.text,
            nameField.text,
            priv,
            passwordField.text,
            cardField.text,
            groupSpin.value
        )
        root.hasErrors = Boolean(res.hasErrors)
        root.hasWarnings = Boolean(res.hasWarnings)
        root.validationSummary = res.summary || ""
    }

    onOpened: {
        userIdField.text = initialUserId
        nameField.text = initialName
        const idx = roleCodes.indexOf(initialPrivilege)
        roleCombo.currentIndex = idx >= 0 ? idx : 0
        passwordField.text = initialPassword
        cardField.text = initialCard
        groupSpin.value = Math.max(1, initialGroup)
        showAdvanced = (initialGroup > 1)
        runValidation()
        userIdField.forceActiveFocus()
    }

    contentItem: ColumnLayout {
        spacing: 14

        GridLayout {
            Layout.fillWidth: true
            columns: 2
            columnSpacing: 14
            rowSpacing: 10

            // Row 1: Employee ID
            Label {
                Layout.preferredWidth: 115
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                horizontalAlignment: Text.AlignRight
                text: qsTr("Employee ID:")
                font.pointSize: TypeScale.body
            }
            TextField {
                id: userIdField
                Layout.fillWidth: true
                placeholderText: qsTr("e.g. 1001")
                font.pointSize: TypeScale.body
                onTextChanged: root.runValidation()
            }

            Item { implicitHeight: 1; Accessible.ignored: true }
            Label {
                Layout.fillWidth: true
                Layout.topMargin: -6
                Layout.bottomMargin: 4
                text: qsTr("%1 / 23 bytes (shown on DTR keypad)").arg(root.idByteLen)
                font.pointSize: TypeScale.caption
                color: root.idByteLen > 23 ? Theme.errorFg : root.palette.placeholderText
            }

            // Row 2: Employee Name
            Label {
                Layout.preferredWidth: 115
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                horizontalAlignment: Text.AlignRight
                text: qsTr("Employee Name:")
                font.pointSize: TypeScale.body
            }
            TextField {
                id: nameField
                Layout.fillWidth: true
                placeholderText: qsTr("Full name shown on DTR screen")
                font.pointSize: TypeScale.body
                onTextChanged: root.runValidation()
            }

            Item { implicitHeight: 1; Accessible.ignored: true }
            Label {
                Layout.fillWidth: true
                Layout.topMargin: -6
                Layout.bottomMargin: 4
                text: qsTr("%1 / 23 bytes (UTF-8 hardware limit)").arg(root.nameByteLen)
                font.pointSize: TypeScale.caption
                color: root.nameByteLen > 23 ? Theme.errorFg : root.palette.placeholderText
            }

            // Row 3: Role
            Label {
                Layout.preferredWidth: 115
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                horizontalAlignment: Text.AlignRight
                text: qsTr("Role:")
                font.pointSize: TypeScale.body
            }
            ComboBox {
                id: roleCombo
                Layout.fillWidth: true
                font.pointSize: TypeScale.body
                model: [
                    qsTr("Employee"),
                    qsTr("Super Admin")
                ]
                onActivated: root.runValidation()
            }

            // Row 4: Passcode
            Label {
                Layout.preferredWidth: 115
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                horizontalAlignment: Text.AlignRight
                text: root.isSuperAdmin ? qsTr("Passcode*:") : qsTr("Passcode:")
                font.pointSize: TypeScale.body
            }
            TextField {
                id: passwordField
                Layout.fillWidth: true
                placeholderText: root.isSuperAdmin
                                 ? qsTr("Required for Super Admin (up to 8 digits)")
                                 : qsTr("Optional, up to 8 digits")
                font.pointSize: TypeScale.body
                onTextChanged: root.runValidation()
            }

            Item { implicitHeight: 1; Accessible.ignored: true }
            Label {
                Layout.fillWidth: true
                Layout.topMargin: -6
                Layout.bottomMargin: 4
                text: root.isSuperAdmin
                      ? qsTr("Required numeric passcode for Super Admin (%1 / 8 bytes)").arg(root.passByteLen)
                      : qsTr("%1 / 8 bytes").arg(root.passByteLen)
                font.pointSize: TypeScale.caption
                color: (root.passByteLen > 8 || (root.isSuperAdmin && root.passByteLen === 0))
                       ? Theme.errorFg
                       : root.palette.placeholderText
            }

            // Row 5: RFID Card
            Label {
                Layout.preferredWidth: 115
                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                horizontalAlignment: Text.AlignRight
                text: qsTr("RFID Card #:")
                font.pointSize: TypeScale.body
            }
            TextField {
                id: cardField
                Layout.fillWidth: true
                placeholderText: qsTr("Optional (leave blank if unused)")
                font.pointSize: TypeScale.body
                onTextChanged: root.runValidation()
            }
        }

        // Collapsible Advanced section (door access control group & internal slot)
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 8

            CheckBox {
                id: advancedToggle
                checked: root.showAdvanced
                text: qsTr("Advanced (Access Group & Internal Slot)")
                font.pointSize: TypeScale.caption
                onToggled: root.showAdvanced = checked
            }

            Frame {
                Layout.fillWidth: true
                visible: root.showAdvanced
                padding: 12

                GridLayout {
                    anchors.fill: parent
                    columns: 2
                    columnSpacing: 14
                    rowSpacing: 8

                    Label {
                        Layout.preferredWidth: 103
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Access Group:")
                        font.pointSize: TypeScale.body
                    }
                    SpinBox {
                        id: groupSpin
                        Layout.alignment: Qt.AlignLeft
                        from: 1
                        to: 99
                        value: 1
                        font.pointSize: TypeScale.body
                        onValueModified: root.runValidation()
                    }

                    Item { implicitHeight: 1; Accessible.ignored: true }
                    Label {
                        Layout.fillWidth: true
                        Layout.topMargin: -4
                        text: qsTr("Door access control group (leave at 1 for DTR only)")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                    }

                    Label {
                        Layout.preferredWidth: 103
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Internal Slot:")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                    }
                    Label {
                        Layout.fillWidth: true
                        text: root.editMode
                              ? qsTr("UID %1 (locked to preserve enrolled biometrics)").arg(root.uidValue)
                              : qsTr("UID %1 (auto-assigned safe slot)").arg(root.uidValue)
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                    }
                }
            }
        }

        Rectangle {
            Layout.fillWidth: true
            implicitHeight: valLabel.implicitHeight + 20
            radius: 4
            color: root.hasErrors
                   ? Theme.errorBg
                   : (root.hasWarnings ? Theme.warningBg : Theme.readyBg)
            border.color: root.hasErrors
                          ? Theme.errorFg
                          : (root.hasWarnings ? Theme.warningFg : Theme.readyFg)
            border.width: 1

            Label {
                id: valLabel
                anchors.fill: parent
                anchors.margins: 10
                text: root.validationSummary
                font.pointSize: TypeScale.caption
                color: root.hasErrors
                       ? Theme.errorFg
                       : (root.hasWarnings ? Theme.warningFg : Theme.readyFg)
                wrapMode: Text.WordWrap
            }
        }
    }

    footer: DialogButtonBox {
        Button {
            text: qsTr("Cancel")
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            onClicked: root.reject()
        }

        Button {
            highlighted: true
            enabled: !root.hasErrors
            text: root.editMode ? qsTr("Save Changes") : qsTr("Add Employee")
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            onClicked: {
                const priv = root.roleCodes[roleCombo.currentIndex] ?? 0
                root.submitted(
                    root.uidValue,
                    userIdField.text,
                    nameField.text,
                    priv,
                    passwordField.text,
                    cardField.text,
                    groupSpin.value
                )
                root.accept()
            }
        }
    }
}
