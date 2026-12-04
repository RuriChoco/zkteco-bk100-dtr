import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Rectangle {
    id: root

    property string severity: "ready"
    property string message: ""
    property string actionLabel: ""
    property bool dismissible: false

    signal actionClicked()
    signal dismissed()

    readonly property color bgColor: severity === "error"
                                     ? Theme.errorBg
                                     : (severity === "warning" ? Theme.warningBg : Theme.readyBg)
    readonly property color fgColor: severity === "error"
                                     ? Theme.errorFg
                                     : (severity === "warning" ? Theme.warningFg : Theme.readyFg)
    readonly property string prefixTag: severity === "error"
                                        ? qsTr("[Error]")
                                        : (severity === "warning" ? qsTr("[Warning]") : qsTr("[Ready]"))

    visible: message.length > 0
    implicitHeight: bannerRow.implicitHeight + 16
    color: bgColor
    border.color: fgColor
    border.width: 1
    radius: 4

    RowLayout {
        id: bannerRow
        anchors.fill: parent
        anchors.margins: 8
        spacing: 10

        Label {
            Layout.fillWidth: true
            text: qsTr("%1 %2").arg(root.prefixTag).arg(root.message)
            font.pointSize: TypeScale.body
            color: root.fgColor
            wrapMode: Text.WordWrap
        }

        Button {
            visible: root.actionLabel.length > 0
            text: root.actionLabel
            font.pointSize: TypeScale.body
            onClicked: root.actionClicked()
        }

        Button {
            visible: root.dismissible
            text: qsTr("Dismiss")
            font.pointSize: TypeScale.body
            onClicked: root.dismissed()
        }
    }
}
