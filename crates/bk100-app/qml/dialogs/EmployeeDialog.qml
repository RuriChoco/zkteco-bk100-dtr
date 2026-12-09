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
    property string initialFullLegalName: ""
    property int initialPrivilege: 0
    property string initialPassword: ""
    property string initialCard: ""
    property int initialGroup: 1

    property bool hasErrors: false
    property bool hasWarnings: false
    property string validationSummary: ""
    property bool showAdvanced: false

    readonly property var roleCodes: [0, 14]
    readonly property bool isSuperAdmin: (roleCodes[roleCombo.currentIndex] ?? 0) === 14
    readonly property int nameByteLen: appController.utf8ByteLength(nameField.text.trim())
    readonly property int passByteLen: appController.utf8ByteLength(passwordField.text.trim())
    readonly property int idByteLen: appController.utf8ByteLength(userIdField.text.trim())

    signal submitted(int uid, string userId, string name, string fullLegalName, int privilege, string password, string cardStr, int group)

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(580, Math.max(400, (Overlay.overlay ? Overlay.overlay.width : 800) - 48))
    padding: 16
    title: editMode ? qsTr("Edit Employee") : qsTr("Add Employee")
    modal: true
    closePolicy: Popup.CloseOnEscape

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
        const legalTrim = initialFullLegalName.trim()
        const nameTrim = initialName.trim()
        sameNameCheck.checked = (legalTrim.length === 0 || legalTrim === nameTrim)
        fullLegalNameField.text = sameNameCheck.checked ? initialName : initialFullLegalName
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
        spacing: 10

        ScrollView {
            contentWidth: availableWidth
            implicitHeight: Math.min(
                formCol.implicitHeight,
                Math.max(220, (Overlay.overlay ? Overlay.overlay.height : 700) - 180)
            )
            clip: true
            Layout.fillWidth: true

            ColumnLayout {
                id: formCol
                width: parent.width
                spacing: 10

                GridLayout {
                    columns: 2
                    columnSpacing: 14
                    rowSpacing: 8
                    Layout.fillWidth: true

                    // Row 1: Employee ID
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Employee ID:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    TextField {
                        id: userIdField
                        placeholderText: qsTr("e.g. 1001")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                        onTextChanged: root.runValidation()
                    }

                    Item { implicitHeight: 1; Accessible.ignored: true }
                    Label {
                        text: qsTr("%1 / 23 bytes (shown on DTR keypad)").arg(root.idByteLen)
                        font.pointSize: TypeScale.caption
                        color: root.idByteLen > 23 ? Theme.errorFg : root.palette.placeholderText
                        Layout.fillWidth: true
                        Layout.topMargin: -4
                        Layout.bottomMargin: 2
                    }

                    // Row 2: Device Name (23-byte machine limit)
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Device Name:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    TextField {
                        id: nameField
                        placeholderText: qsTr("Short ASCII name on machine (max 23 bytes)")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                        onTextChanged: {
                            if (sameNameCheck.checked) {
                                fullLegalNameField.text = text
                            }
                            root.runValidation()
                        }
                    }

                    Item { implicitHeight: 1; Accessible.ignored: true }
                    Label {
                        text: qsTr("%1 / 23 bytes (UTF-8 hardware limit; avoid Ñ/ñ on machine)").arg(root.nameByteLen)
                        font.pointSize: TypeScale.caption
                        color: root.nameByteLen > 23 ? Theme.errorFg : root.palette.placeholderText
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                        Layout.topMargin: -4
                        Layout.bottomMargin: 2
                    }

                    // Frictionless sync toggle between Device Name and Full Legal Name
                    Item { implicitHeight: 1; Accessible.ignored: true }
                    CheckBox {
                        id: sameNameCheck
                        checked: true
                        text: qsTr("Full legal name is the same as Device Name")
                        font.pointSize: TypeScale.caption
                        Layout.fillWidth: true
                        onToggled: {
                            if (checked) {
                                fullLegalNameField.text = nameField.text
                            } else {
                                fullLegalNameField.forceActiveFocus()
                            }
                        }
                    }

                    // Row 3: Full Legal Name (DPWH export name, supports Ñ/ñ and long names)
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Full Legal Name:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    TextField {
                        id: fullLegalNameField
                        enabled: !sameNameCheck.checked
                        placeholderText: qsTr("Complete legal name for DPWH DTR export (supports Ñ/ñ)")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                    }

                    Item { implicitHeight: 1; Accessible.ignored: true }
                    Label {
                        text: qsTr("Used on exported DPWH DTR files. Supports Ñ/ñ and long names.")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                        Layout.topMargin: -4
                        Layout.bottomMargin: 2
                    }

                    // Row 4: Role
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Role:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    ComboBox {
                        id: roleCombo
                        font.pointSize: TypeScale.body
                        model: [
                            qsTr("Employee"),
                            qsTr("Super Admin")
                        ]
                        Layout.fillWidth: true
                        onActivated: root.runValidation()
                    }

                    // Row 5: Passcode
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: root.isSuperAdmin ? qsTr("Passcode*:") : qsTr("Passcode:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    TextField {
                        id: passwordField
                        placeholderText: root.isSuperAdmin
                                         ? qsTr("Required for Super Admin (up to 8 digits)")
                                         : qsTr("Optional, up to 8 digits")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                        onTextChanged: root.runValidation()
                    }

                    Item { implicitHeight: 1; Accessible.ignored: true }
                    Label {
                        text: root.isSuperAdmin
                              ? qsTr("Required numeric passcode for Super Admin (%1 / 8 bytes)").arg(root.passByteLen)
                              : qsTr("%1 / 8 bytes").arg(root.passByteLen)
                        font.pointSize: TypeScale.caption
                        color: (root.passByteLen > 8 || (root.isSuperAdmin && root.passByteLen === 0))
                               ? Theme.errorFg
                               : root.palette.placeholderText
                        Layout.fillWidth: true
                        Layout.topMargin: -4
                        Layout.bottomMargin: 2
                    }

                    // Row 6: RFID Card
                    Label {
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("RFID Card #:")
                        font.pointSize: TypeScale.body
                        Layout.preferredWidth: 122
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                    }
                    TextField {
                        id: cardField
                        placeholderText: qsTr("Optional (leave blank if unused)")
                        font.pointSize: TypeScale.body
                        Layout.fillWidth: true
                        onTextChanged: root.runValidation()
                    }
                }

                // Collapsible Advanced section (door access control group & internal slot)
                ColumnLayout {
                    spacing: 8
                    Layout.fillWidth: true

                    CheckBox {
                        id: advancedToggle
                        checked: root.showAdvanced
                        text: qsTr("Advanced (Access Group & Internal Slot)")
                        font.pointSize: TypeScale.caption
                        onToggled: root.showAdvanced = checked
                    }

                    Frame {
                        visible: root.showAdvanced
                        padding: 12
                        Layout.fillWidth: true

                        GridLayout {
                            anchors.fill: parent
                            columns: 2
                            columnSpacing: 14
                            rowSpacing: 8

                            Label {
                                horizontalAlignment: Text.AlignRight
                                text: qsTr("Access Group:")
                                font.pointSize: TypeScale.body
                                Layout.preferredWidth: 110
                                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                            }
                            SpinBox {
                                id: groupSpin
                                from: 1
                                to: 99
                                value: 1
                                font.pointSize: TypeScale.body
                                Layout.alignment: Qt.AlignLeft
                                onValueModified: root.runValidation()
                            }

                            Item { implicitHeight: 1; Accessible.ignored: true }
                            Label {
                                text: qsTr("Door access control group (leave at 1 for DTR only)")
                                font.pointSize: TypeScale.caption
                                color: root.palette.placeholderText
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                                Layout.topMargin: -4
                            }

                            Label {
                                horizontalAlignment: Text.AlignRight
                                text: qsTr("Internal Slot:")
                                font.pointSize: TypeScale.caption
                                color: root.palette.placeholderText
                                Layout.preferredWidth: 110
                                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                            }
                            Label {
                                text: root.editMode
                                      ? qsTr("UID %1 (locked to preserve enrolled biometrics)").arg(root.uidValue)
                                      : qsTr("UID %1 (auto-assigned safe slot)").arg(root.uidValue)
                                font.pointSize: TypeScale.caption
                                color: root.palette.placeholderText
                                wrapMode: Text.WordWrap
                                Layout.fillWidth: true
                            }
                        }
                    }
                }
            }
        }

        Rectangle {
            implicitHeight: valLabel.implicitHeight + 18
            radius: 4
            color: root.hasErrors
                   ? Theme.errorBg
                   : (root.hasWarnings ? Theme.warningBg : Theme.readyBg)
            border.color: root.hasErrors
                          ? Theme.errorFg
                          : (root.hasWarnings ? Theme.warningFg : Theme.readyFg)
            border.width: 1
            Layout.fillWidth: true

            Label {
                id: valLabel
                anchors.fill: parent
                anchors.margins: 9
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
                const legal = sameNameCheck.checked ? nameField.text : fullLegalNameField.text
                root.submitted(
                    root.uidValue,
                    userIdField.text,
                    nameField.text,
                    legal,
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
