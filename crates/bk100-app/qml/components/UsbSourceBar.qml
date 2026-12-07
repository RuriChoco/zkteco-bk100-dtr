import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

ColumnLayout {
    id: root

    property string screenTitle: qsTr("Home")
    property bool showBackButton: false
    property string folderDisplay: ""
    property string summaryText: ""

    signal backRequested()
    signal selectUsbRequested()
    signal refreshRequested()

    spacing: 0

    Pane {
        id: barPane
        Layout.fillWidth: true
        topPadding: 5
        bottomPadding: 5
        leftPadding: 12
        rightPadding: 12
        Accessible.role: Accessible.ToolBar
        Accessible.name: qsTr("Top Navigation and USB Source Bar")

        RowLayout {
            spacing: 8

            ToolButton {
                id: backButton
                visible: root.showBackButton
                Layout.minimumWidth: implicitWidth
                text: qsTr("Home")
                icon.name: "go-home"
                font.pointSize: TypeScale.body
                onClicked: root.backRequested()
            }

            Label {
                text: root.showBackButton
                      ? qsTr("Home / %1").arg(root.screenTitle)
                      : root.screenTitle
                font.pointSize: TypeScale.body
                font.weight: Font.Medium
            }

            ToolSeparator {
                Accessible.ignored: true
            }

            Label {
                Layout.fillWidth: true
                text: root.folderDisplay.length > 0
                      ? root.folderDisplay
                      : qsTr("No USB drive loaded")
                font.pointSize: TypeScale.body
                elide: Text.ElideMiddle
            }

            Label {
                visible: root.folderDisplay.length > 0 && root.summaryText.length > 0
                text: root.summaryText
                font.pointSize: TypeScale.caption
                color: barPane.palette.placeholderText
            }

            ToolButton {
                Layout.minimumWidth: implicitWidth
                text: qsTr("Select USB Drive...")
                icon.name: appController.usbIconName
                font.pointSize: TypeScale.body
                onClicked: root.selectUsbRequested()
            }

            ToolButton {
                Layout.minimumWidth: implicitWidth
                text: qsTr("Refresh")
                icon.name: "view-refresh"
                font.pointSize: TypeScale.body
                onClicked: root.refreshRequested()
            }
        }
    }

    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 1
        color: barPane.palette.mid
        Accessible.ignored: true
    }
}
