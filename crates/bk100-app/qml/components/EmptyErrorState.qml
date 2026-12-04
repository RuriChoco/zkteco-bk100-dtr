import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Item {
    id: root

    property string title: ""
    property string description: ""
    property string actionLabel: ""
    property string secondaryLabel: ""
    property bool isError: false
    property bool isLoading: false

    signal primaryClicked()
    signal secondaryClicked()

    ColumnLayout {
        anchors.centerIn: parent
        width: Math.min(parent.width - 48, 520)
        spacing: 12

        BusyIndicator {
            Layout.alignment: Qt.AlignHCenter
            visible: root.isLoading
            running: root.isLoading
        }

        Label {
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignHCenter
            text: root.isError ? qsTr("[Error] %1").arg(root.title) : root.title
            font.pointSize: TypeScale.heading
            font.weight: Font.Medium
            color: root.isError ? Theme.errorFg : root.palette.windowText
            wrapMode: Text.WordWrap
        }

        Label {
            Layout.fillWidth: true
            Layout.maximumWidth: 500
            horizontalAlignment: Text.AlignHCenter
            text: root.description
            font.pointSize: TypeScale.body
            color: root.palette.placeholderText
            wrapMode: Text.WordWrap
        }

        RowLayout {
            Layout.alignment: Qt.AlignHCenter
            spacing: 10
            visible: !root.isLoading && (root.actionLabel.length > 0 || root.secondaryLabel.length > 0)

            Button {
                visible: root.actionLabel.length > 0
                highlighted: true
                text: root.actionLabel
                font.pointSize: TypeScale.body
                onClicked: root.primaryClicked()
            }

            Button {
                visible: root.secondaryLabel.length > 0
                text: root.secondaryLabel
                font.pointSize: TypeScale.body
                onClicked: root.secondaryClicked()
            }
        }
    }
}
