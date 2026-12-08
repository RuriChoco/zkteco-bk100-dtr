import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Frame {
    id: root

    property var selectedEmployee: null

    implicitHeight: 220

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            Layout.fillWidth: true
            spacing: 10

            Label {
                text: qsTr("Technical Details (IT Diagnostics)")
                font.pointSize: TypeScale.body
                font.weight: Font.Medium
            }

            TabBar {
                id: techTabs
                Layout.fillWidth: true

                TabButton {
                    text: qsTr("Selected Record")
                    font.pointSize: TypeScale.caption
                }
                TabButton {
                    text: qsTr("72-Byte Hex")
                    font.pointSize: TypeScale.caption
                }
                TabButton {
                    text: qsTr("Drive and Files")
                    font.pointSize: TypeScale.caption
                }
            }
        }

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: techTabs.currentIndex

            // Tab 0: Selected record metadata
            ScrollView {
                clip: true

                GridLayout {
                    columns: 4
                    columnSpacing: 14
                    rowSpacing: 6
                    width: parent.width

                    Label { text: qsTr("Internal Slot (UID):"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? String(root.selectedEmployee.uid) : qsTr("-"); font.pointSize: TypeScale.caption }
                    Label { text: qsTr("Employee ID (PIN2):"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? root.selectedEmployee.userId : qsTr("-"); font.pointSize: TypeScale.caption }

                    Label { text: qsTr("Role Code:"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? qsTr("%1 (%2)").arg(root.selectedEmployee.roleLabel).arg(root.selectedEmployee.privilege) : qsTr("-"); font.pointSize: TypeScale.caption }
                    Label { text: qsTr("Access Group:"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? String(root.selectedEmployee.group) : qsTr("-"); font.pointSize: TypeScale.caption }

                    Label { text: qsTr("RFID Card:"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? String(root.selectedEmployee.card) : qsTr("-"); font.pointSize: TypeScale.caption }
                    Label { text: qsTr("Biometrics:"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { text: root.selectedEmployee ? root.selectedEmployee.biometricsTech : qsTr("-"); font.pointSize: TypeScale.caption }
                }
            }

            // Tab 1: Raw 72-byte hex preview
            TextArea {
                readOnly: true
                font.family: Theme.monoFamily
                font.pointSize: TypeScale.caption
                text: root.selectedEmployee ? root.selectedEmployee.hexDump : qsTr("Select an employee row to inspect its 72-byte user.dat record.")
            }

            // Tab 2: Drive preflight & file inventory
            RowLayout {
                spacing: 12

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: appController.fileInventoryModel
                    delegate: Label {
                        required property string name
                        required property var sizeBytes
                        width: ListView.view.width
                        text: qsTr("%1 (%2 bytes)").arg(name).arg(sizeBytes)
                        font.pointSize: TypeScale.caption
                        elide: Text.ElideRight
                    }
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    model: appController.preflightModel
                    delegate: Label {
                        required property string severity
                        required property string message
                        width: ListView.view.width
                        text: qsTr("[%1] %2").arg(severity.toUpperCase()).arg(message)
                        font.pointSize: TypeScale.caption
                        wrapMode: Text.WordWrap
                    }
                }
            }
        }
    }
}
