import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Item {
    id: root

    signal openEmployees()
    signal openSchedule()
    signal openExport()
    signal openSettings()
    signal selectUsbRequested()
    signal createNewUserDatRequested()
    signal exitRequested()

    ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            width: Math.min(parent.width - 48, 860)
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 18

            Item { implicitHeight: 12; Accessible.ignored: true }

            // Header & orientation
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 6

                Label {
                    text: qsTr("ZKTeco BK100Pro for DPWH R-IX")
                    font.pointSize: TypeScale.heading
                    font.weight: Font.Medium
                }

                Label {
                    Layout.fillWidth: true
                    Layout.maximumWidth: 640
                    text: qsTr("Select a task below. Connect your BK100 Pro USB drive above to load employee and attendance records.")
                    font.pointSize: TypeScale.body
                    color: root.palette.placeholderText
                    wrapMode: Text.WordWrap
                }
            }

            // Primary workflow: Employee Staff Data
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("Employee Staff Data")
                font.pointSize: TypeScale.body

                RowLayout {
                    anchors.fill: parent
                    spacing: 16

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 6

                        Label {
                            Layout.fillWidth: true
                            text: qsTr("Manage employee DB records: add, edit, delete staff, or import CSV name lists.")
                            font.pointSize: TypeScale.body
                            wrapMode: Text.WordWrap
                        }

                        Label {
                            text: appController.viewState === "loaded"
                                  ? qsTr("%1").arg(appController.summaryText)
                                  : qsTr("No USB employee file loaded yet.")
                            font.pointSize: TypeScale.caption
                            color: root.palette.placeholderText
                        }
                    }

                    Button {
                        highlighted: true
                        Layout.preferredWidth: 230
                        Layout.alignment: Qt.AlignVCenter
                        text: qsTr("Open Employee Staff Data")
                        icon.name: "user-available"
                        font.pointSize: TypeScale.body
                        onClicked: root.openEmployees()
                    }
                }
            }

            // Secondary tasks
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("Schedule Time Data")
                font.pointSize: TypeScale.body

                RowLayout {
                    anchors.fill: parent
                    spacing: 16

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 6

                        Label {
                            Layout.fillWidth: true
                            text: qsTr("Inspect daily Time IN/OUT and Overtime IN/OUT records with sorting and employee indexing.")
                            font.pointSize: TypeScale.body
                            wrapMode: Text.WordWrap
                        }

                        Label {
                            text: appController.dtrViewState === "loaded"
                                  ? qsTr("%1").arg(appController.dtrSummaryText)
                                  : qsTr("Load an attendance log file (.dat) or USB drive to inspect punches.")
                            font.pointSize: TypeScale.caption
                            color: root.palette.placeholderText
                        }
                    }

                    Button {
                        Layout.preferredWidth: 230
                        Layout.alignment: Qt.AlignVCenter
                        text: qsTr("Open Schedule Time Data")
                        icon.name: "edit-find"
                        font.pointSize: TypeScale.body
                        onClicked: root.openSchedule()
                    }
                }
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: 16

                GroupBox {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    padding: 14
                    title: qsTr("Export")
                    font.pointSize: TypeScale.body

                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 12

                        Label {
                            Layout.fillWidth: true
                            text: qsTr("Export employee lists or daily and raw attendance records to CSV or Excel (.xlsx).")
                            font.pointSize: TypeScale.body
                            wrapMode: Text.WordWrap
                        }

                        Item { Layout.fillHeight: true; Accessible.ignored: true }

                        Button {
                            Layout.alignment: Qt.AlignRight
                            Layout.preferredWidth: 150
                            text: qsTr("Open Export")
                            icon.name: "document-save-as"
                            font.pointSize: TypeScale.body
                            onClicked: root.openExport()
                        }
                    }
                }

                GroupBox {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    padding: 14
                    title: qsTr("Settings")
                    font.pointSize: TypeScale.body

                    ColumnLayout {
                        anchors.fill: parent
                        spacing: 12

                        Label {
                            Layout.fillWidth: true
                            text: qsTr("Configure appearance theme, default export format, and local USB backup settings.")
                            font.pointSize: TypeScale.body
                            wrapMode: Text.WordWrap
                        }

                        Item { Layout.fillHeight: true; Accessible.ignored: true }

                        Button {
                            Layout.alignment: Qt.AlignRight
                            Layout.preferredWidth: 150
                            text: qsTr("Open Settings")
                            icon.name: "document-properties"
                            font.pointSize: TypeScale.body
                            onClicked: root.openSettings()
                        }
                    }
                }
            }

            // Footer with USB / New user.dat shortcuts (when empty) and Exit button
            RowLayout {
                Layout.fillWidth: true
                spacing: 12

                Button {
                    visible: appController.viewState !== "loaded"
                    Layout.minimumWidth: implicitWidth
                    text: qsTr("Select USB Drive...")
                    icon.name: appController.usbIconName
                    font.pointSize: TypeScale.body
                    onClicked: root.selectUsbRequested()
                }

                Button {
                    visible: appController.viewState !== "loaded"
                    Layout.minimumWidth: implicitWidth
                    text: qsTr("Create New user.dat")
                    icon.name: "document-new"
                    font.pointSize: TypeScale.body
                    onClicked: root.createNewUserDatRequested()
                }

                Item { Layout.fillWidth: true; Accessible.ignored: true }

                Button {
                    Layout.preferredWidth: 110
                    text: qsTr("Exit")
                    icon.name: "application-exit"
                    font.pointSize: TypeScale.body
                    onClicked: root.exitRequested()
                }
            }

            Item { implicitHeight: 12; Accessible.ignored: true }
        }
    }
}
