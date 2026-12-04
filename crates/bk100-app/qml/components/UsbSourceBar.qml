import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

ToolBar {
    id: root

    property string screenTitle: qsTr("Home")
    property bool showBackButton: false
    property string folderDisplay: ""
    property string summaryText: ""

    signal backRequested()
    signal selectUsbRequested()
    signal refreshRequested()

    topPadding: 6
    bottomPadding: 6

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        spacing: 10

        Button {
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
            color: root.palette.placeholderText
        }

        Button {
            Layout.minimumWidth: implicitWidth
            text: qsTr("Select USB Drive...")
            icon.name: appController.usbIconName
            font.pointSize: TypeScale.body
            onClicked: root.selectUsbRequested()
        }

        Button {
            Layout.minimumWidth: implicitWidth
            text: qsTr("Refresh")
            icon.name: "view-refresh"
            font.pointSize: TypeScale.body
            onClicked: root.refreshRequested()
        }
    }
}
