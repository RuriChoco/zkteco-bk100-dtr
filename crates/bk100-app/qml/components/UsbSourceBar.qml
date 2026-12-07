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
        topPadding: 5
        bottomPadding: 5
        leftPadding: 12
        rightPadding: 12
        Layout.fillWidth: true
        Accessible.role: Accessible.ToolBar
        Accessible.name: qsTr("Top Navigation and USB Source Bar")

        RowLayout {
            anchors.fill: parent
            spacing: 8

            ToolButton {
                id: backButton
                visible: root.showBackButton
                text: qsTr("Home")
                icon.name: "go-home"
                font.pointSize: TypeScale.body
                Layout.minimumWidth: implicitWidth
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
                text: root.folderDisplay.length > 0
                      ? root.folderDisplay
                      : qsTr("No USB drive loaded")
                font.pointSize: TypeScale.body
                elide: Text.ElideMiddle
                Layout.fillWidth: true
            }

            Label {
                visible: root.folderDisplay.length > 0 && root.summaryText.length > 0
                text: root.summaryText
                font.pointSize: TypeScale.caption
                color: barPane.palette.placeholderText
            }

            ToolButton {
                text: qsTr("Select USB Drive...")
                icon.name: appController.usbIconName
                font.pointSize: TypeScale.body
                Layout.minimumWidth: implicitWidth
                onClicked: root.selectUsbRequested()
            }

            ToolButton {
                text: qsTr("Refresh")
                icon.name: "view-refresh"
                font.pointSize: TypeScale.body
                Layout.minimumWidth: implicitWidth
                onClicked: root.refreshRequested()
            }
        }
    }

    Rectangle {
        implicitHeight: 1
        color: barPane.palette.mid
        Layout.fillWidth: true
        Accessible.ignored: true
    }
}
