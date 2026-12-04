import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Dialog {
    id: root

    signal folderSelected(string folderPath)
    signal createNewRequested(string targetFolder)

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(580, Math.max(400, (Overlay.overlay ? Overlay.overlay.width : 800) - 48))
    height: Math.min(420, Math.max(320, (Overlay.overlay ? Overlay.overlay.height : 600) - 48))
    padding: 16
    title: qsTr("Select USB Drive or Folder")
    modal: true
    closePolicy: Popup.CloseOnEscape

    property int selectedIndex: -1

    onOpened: {
        appController.detectDrives()
        selectedIndex = appController.driveListModel.count > 0 ? 0 : -1
    }

    contentItem: ColumnLayout {
        spacing: 12

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            Label {
                Layout.fillWidth: true
                text: qsTr("Detected removable USB drives:")
                font.pointSize: TypeScale.body
                font.weight: Font.Medium
            }

            Button {
                text: qsTr("Scan Drives")
                icon.name: "view-refresh"
                font.pointSize: TypeScale.body
                onClicked: {
                    appController.detectDrives()
                    root.selectedIndex = appController.driveListModel.count > 0 ? 0 : -1
                }
            }

            Button {
                text: qsTr("Browse Folder...")
                icon.name: "folder-open"
                font.pointSize: TypeScale.body
                onClicked: {
                    const path = appController.pickFolder(
                        qsTr("Choose Folder Containing user.dat"),
                        appController.folderPath
                    )
                    if (path.length > 0) {
                        root.folderSelected(path)
                        root.accept()
                    }
                }
            }
        }

        Frame {
            Layout.fillWidth: true
            Layout.fillHeight: true

            Item {
                anchors.fill: parent

                Label {
                    anchors.centerIn: parent
                    width: parent.width - 24
                    visible: driveList.count === 0
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    font.pointSize: TypeScale.body
                    color: root.palette.placeholderText
                    text: qsTr("No removable USB drives detected. Plug in your DTR flash drive and click Scan Drives, or click Browse Folder.")
                }

                ListView {
                    id: driveList
                    anchors.fill: parent
                    visible: count > 0
                    clip: true
                    currentIndex: root.selectedIndex
                    model: appController.driveListModel

                    delegate: ItemDelegate {
                        required property int index
                        required property string path
                        required property string label
                        required property string fsType
                        required property bool isFat32
                        required property bool hasUserDat

                        width: ListView.view.width
                        highlighted: ListView.isCurrentItem
                        text: qsTr("%1 (%2) - %3%4")
                              .arg(label.length > 0 ? label : path)
                              .arg(fsType.length > 0 ? fsType.toUpperCase() : qsTr("USB"))
                              .arg(hasUserDat ? qsTr("user.dat found") : qsTr("no user.dat"))
                              .arg(isFat32 ? "" : qsTr(" [Not FAT32]"))
                        font.pointSize: TypeScale.body
                        onClicked: {
                            root.selectedIndex = index
                            driveList.currentIndex = index
                        }
                        onDoubleClicked: {
                            root.folderSelected(path)
                            root.accept()
                        }
                    }
                }
            }
        }
    }

    footer: DialogButtonBox {
        Button {
            text: qsTr("Create New user.dat")
            icon.name: "document-new"
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.ActionRole
            onClicked: {
                const item = root.selectedIndex >= 0
                             ? appController.driveListModel.rowAt(root.selectedIndex)
                             : null
                root.createNewRequested(item && item.path ? item.path : "")
                root.accept()
            }
        }

        Button {
            text: qsTr("Cancel")
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            onClicked: root.reject()
        }

        Button {
            highlighted: true
            enabled: root.selectedIndex >= 0 && appController.driveListModel.count > 0
            text: qsTr("Open Selected Drive")
            icon.name: appController.usbIconName
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            onClicked: {
                const item = appController.driveListModel.rowAt(root.selectedIndex)
                if (item && item.path) {
                    root.folderSelected(item.path)
                    root.accept()
                }
            }
        }
    }
}
