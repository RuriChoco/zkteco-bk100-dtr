import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

ColumnLayout {
    id: root

    property string summaryText: ""
    property string detailText: ""

    spacing: 0

    Rectangle {
        implicitHeight: 1
        color: footerPane.palette.mid
        Layout.fillWidth: true
        Accessible.ignored: true
    }

    Pane {
        id: footerPane
        topPadding: 5
        bottomPadding: 5
        leftPadding: 14
        rightPadding: 14
        Layout.fillWidth: true
        Accessible.role: Accessible.StatusBar
        Accessible.name: qsTr("Workspace Status Bar")

        RowLayout {
            anchors.fill: parent
            spacing: 12

            Label {
                text: root.summaryText
                font.pointSize: TypeScale.caption
                color: footerPane.palette.placeholderText
                elide: Text.ElideRight
                Layout.fillWidth: true
                Layout.minimumWidth: 80
            }

            Label {
                visible: root.detailText.length > 0
                text: root.detailText
                font.pointSize: TypeScale.caption
                color: footerPane.palette.placeholderText
            }
        }
    }
}
