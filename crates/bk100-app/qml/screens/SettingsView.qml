import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Item {
    id: root

    signal selectUsbRequested()

    property bool showDetailedChecks: false

    ScrollView {
        anchors.fill: parent
        contentWidth: availableWidth

        ColumnLayout {
            width: Math.min(parent.width - 48, 760)
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 16

            Item { implicitHeight: 8; Accessible.ignored: true }

            Label {
                text: qsTr("Settings")
                font.pointSize: TypeScale.heading
                font.weight: Font.Medium
            }

            // Software preferences
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("Software Configuration")
                font.pointSize: TypeScale.body

                GridLayout {
                    anchors.fill: parent
                    columns: 2
                    columnSpacing: 16
                    rowSpacing: 12

                    Label {
                        Layout.preferredWidth: 165
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Appearance Theme:")
                        font.pointSize: TypeScale.body
                    }
                    ComboBox {
                        id: themeCombo
                        Layout.preferredWidth: 230
                        Layout.alignment: Qt.AlignLeft
                        font.pointSize: TypeScale.body
                        model: [qsTr("System Default"), qsTr("Light"), qsTr("Dark")]
                        currentIndex: appController.themeMode === "light"
                                      ? 1
                                      : (appController.themeMode === "dark" ? 2 : 0)
                        onActivated: {
                            const modes = ["system", "light", "dark"]
                            appController.themeMode = modes[currentIndex] || "system"
                        }
                    }

                    Label {
                        Layout.preferredWidth: 165
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Default Export Format:")
                        font.pointSize: TypeScale.body
                    }
                    ComboBox {
                        id: exportFmtCombo
                        Layout.preferredWidth: 230
                        Layout.alignment: Qt.AlignLeft
                        font.pointSize: TypeScale.body
                        model: [qsTr("CSV (.csv)"), qsTr("Excel Workbook (.xlsx)")]
                        currentIndex: appController.defaultExportFormat === "xlsx" ? 1 : 0
                        onActivated: {
                            appController.defaultExportFormat = currentIndex === 1 ? "xlsx" : "csv"
                        }
                    }

                    Label {
                        Layout.preferredWidth: 165
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Motion Preference:")
                        font.pointSize: TypeScale.body
                    }
                    CheckBox {
                        Layout.alignment: Qt.AlignLeft
                        checked: appController.reducedMotion
                        text: qsTr("Reduce UI animations")
                        font.pointSize: TypeScale.body
                        onToggled: appController.reducedMotion = checked
                    }

                    Label {
                        Layout.preferredWidth: 165
                        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                        horizontalAlignment: Text.AlignRight
                        text: qsTr("Local Backup Folder:")
                        font.pointSize: TypeScale.body
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10

                        Label {
                            Layout.fillWidth: true
                            text: appController.localBackupDir
                            font.pointSize: TypeScale.caption
                            color: root.palette.placeholderText
                            elide: Text.ElideMiddle
                        }

                        Button {
                            Layout.minimumWidth: implicitWidth
                            text: qsTr("Open Folder")
                            icon.name: "folder-open"
                            font.pointSize: TypeScale.caption
                            onClicked: appController.openLocalBackupFolder()
                        }
                    }
                }
            }

            // Configurable DTR & Overtime punch classification rules
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("Attendance & Overtime Rules")
                font.pointSize: TypeScale.body

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 10

                    CheckBox {
                        Layout.fillWidth: true
                        checked: appController.dtrAutoHalfDay
                        text: qsTr("Auto-detect half-day AM and PM shifts")
                        font.pointSize: TypeScale.body
                        onToggled: appController.dtrAutoHalfDay = checked
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: 24
                        Layout.topMargin: -6
                        text: qsTr("Automatically places 2-punch half-day logs into AM In/Out or PM In/Out based on punch timestamps.")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                    }

                    CheckBox {
                        Layout.fillWidth: true
                        checked: appController.dtrWeekendAsOt
                        text: qsTr("Treat Saturday and Sunday punches as Overtime")
                        font.pointSize: TypeScale.body
                        onToggled: appController.dtrWeekendAsOt = checked
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: 24
                        Layout.topMargin: -6
                        text: qsTr("Routes weekend scans into OT AM/PM even when staff did not press the OT key on the BK100 Pro.")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                    }

                    CheckBox {
                        Layout.fillWidth: true
                        checked: appController.dtrAutoExtraPunchOt
                        text: qsTr("Treat extra weekday punches (6+ taps) as Overtime")
                        font.pointSize: TypeScale.body
                        onToggled: appController.dtrAutoExtraPunchOt = checked
                    }
                    Label {
                        Layout.fillWidth: true
                        Layout.leftMargin: 24
                        Layout.topMargin: -6
                        text: qsTr("Routes 5th and 6th punches on regular workdays into OT AM/PM when the OT key was not pressed.")
                        font.pointSize: TypeScale.caption
                        color: root.palette.placeholderText
                        wrapMode: Text.WordWrap
                    }
                }
            }

            // Calm USB-only snapshot summary (detailed checks collapsed by default)
            GroupBox {
                Layout.fillWidth: true
                padding: 14
                title: qsTr("USB Snapshot Overview")
                font.pointSize: TypeScale.body

                ColumnLayout {
                    anchors.fill: parent
                    spacing: 12

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12
                        visible: appController.configViewState !== "loaded"

                        Label {
                            Layout.fillWidth: true
                            text: qsTr("No USB drive loaded. Select a BK100 Pro USB drive to inspect its exported files.")
                            font.pointSize: TypeScale.body
                            color: root.palette.placeholderText
                            wrapMode: Text.WordWrap
                        }

                        Button {
                            Layout.minimumWidth: implicitWidth
                            text: qsTr("Select USB Drive...")
                            icon.name: appController.usbIconName
                            font.pointSize: TypeScale.body
                            onClicked: root.selectUsbRequested()
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 12
                        visible: appController.configViewState === "loaded"

                        GridLayout {
                            Layout.fillWidth: true
                            columns: 2
                            columnSpacing: 16
                            rowSpacing: 10

                            Label {
                                Layout.preferredWidth: 165
                                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                                horizontalAlignment: Text.AlignRight
                                text: qsTr("Active USB Source:")
                                font.pointSize: TypeScale.body
                            }
                            Label {
                                Layout.fillWidth: true
                                text: appController.folderDisplay
                                font.pointSize: TypeScale.body
                                elide: Text.ElideMiddle
                            }

                            Label {
                                Layout.preferredWidth: 165
                                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                                horizontalAlignment: Text.AlignRight
                                text: qsTr("File Checks:")
                                font.pointSize: TypeScale.body
                            }
                            Label {
                                Layout.fillWidth: true
                                text: appController.configSummaryText
                                font.pointSize: TypeScale.body
                            }

                            Label {
                                Layout.preferredWidth: 165
                                Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
                                horizontalAlignment: Text.AlignRight
                                text: qsTr("Backup Archive:")
                                font.pointSize: TypeScale.body
                            }
                            Label {
                                Layout.fillWidth: true
                                text: appController.configBackupStatus
                                font.pointSize: TypeScale.body
                                elide: Text.ElideRight
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10

                            Button {
                                checkable: true
                                checked: root.showDetailedChecks
                                Layout.minimumWidth: implicitWidth
                                text: root.showDetailedChecks
                                      ? qsTr("Hide Detailed Checks")
                                      : qsTr("Show Detailed Checks")
                                icon.name: "help-about"
                                font.pointSize: TypeScale.body
                                onToggled: root.showDetailedChecks = checked
                            }

                            Item { Layout.fillWidth: true; Accessible.ignored: true }

                            Button {
                                Layout.minimumWidth: implicitWidth
                                text: qsTr("Export USB Report...")
                                icon.name: "document-save-as"
                                font.pointSize: TypeScale.body
                                onClicked: {
                                    const path = appController.pickSaveFile(
                                        qsTr("Save USB Diagnostic Report"),
                                        "bk100_usb_report.txt",
                                        qsTr("Text files (*.txt);;All files (*)")
                                    )
                                    if (path.length > 0) {
                                        appController.exportDiagnosticReport(path)
                                    }
                                }
                            }
                        }

                        Frame {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 200
                            padding: 8
                            visible: root.showDetailedChecks

                            ListView {
                                anchors.fill: parent
                                clip: true
                                reuseItems: true
                                spacing: 4
                                model: appController.configCheckModel
                                ScrollBar.vertical: ScrollBar {}

                                delegate: RowLayout {
                                    required property string severity
                                    required property string title
                                    required property string detail

                                    width: ListView.view.width
                                    spacing: 10

                                    Label {
                                        Layout.preferredWidth: 74
                                        text: severity === "error"
                                              ? qsTr("[Error]")
                                              : (severity === "warning" ? qsTr("[Warning]") : qsTr("[Ready]"))
                                        font.pointSize: TypeScale.caption
                                        color: severity === "error"
                                               ? Theme.errorFg
                                               : (severity === "warning" ? Theme.warningFg : Theme.readyFg)
                                    }
                                    Label {
                                        Layout.preferredWidth: 220
                                        text: title
                                        font.pointSize: TypeScale.caption
                                        font.weight: Font.Medium
                                        wrapMode: Text.WordWrap
                                    }
                                    Label {
                                        Layout.fillWidth: true
                                        text: detail
                                        font.pointSize: TypeScale.caption
                                        color: root.palette.placeholderText
                                        wrapMode: Text.WordWrap
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Item { implicitHeight: 8; Accessible.ignored: true }
        }
    }
}
