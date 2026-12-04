import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Bk100.Theme

Dialog {
    id: root

    signal imported()

    property string csvPath: ""
    property bool previewOk: false
    property int addedCount: 0
    property int updatedCount: 0
    property int errorCount: 0
    property bool hasBlockingConflicts: false
    property string statusMessage: ""

    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(720, Math.max(460, (Overlay.overlay ? Overlay.overlay.width : 800) - 48))
    height: Math.min(540, Math.max(380, (Overlay.overlay ? Overlay.overlay.height : 600) - 48))
    title: qsTr("Import Employee List (CSV)")
    modal: true
    closePolicy: Popup.CloseOnEscape

    function loadPreview(path) {
        if (!path || path.length === 0) {
            return
        }
        csvPath = path
        const res = appController.previewCsv(path)
        previewOk = Boolean(res.ok)
        addedCount = res.addedCount || 0
        updatedCount = res.updatedCount || 0
        errorCount = res.errorCount || 0
        hasBlockingConflicts = Boolean(res.hasBlockingConflicts)
        if (!previewOk) {
            statusMessage = res.errorMessage || qsTr("Could not read CSV file.")
        } else if (hasBlockingConflicts) {
            statusMessage = res.conflictSummary || qsTr("Resolve duplicate or invalid rows before importing.")
        } else {
            statusMessage = qsTr("Ready: %1 to add, %2 to update, %3 errors.")
                .arg(addedCount)
                .arg(updatedCount)
                .arg(errorCount)
        }
    }

    contentItem: ColumnLayout {
        spacing: 10

        Label {
            Layout.fillWidth: true
            text: qsTr("Required columns: employee_id, name. Optional: role, password, card, group.")
            font.pointSize: TypeScale.body
            wrapMode: Text.WordWrap
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 8

            TextField {
                Layout.fillWidth: true
                readOnly: true
                text: root.csvPath
                placeholderText: qsTr("Choose a .csv file to preview rows...")
                font.pointSize: TypeScale.body
            }

            Button {
                text: qsTr("Choose CSV...")
                icon.name: "document-open"
                font.pointSize: TypeScale.body
                onClicked: {
                    const path = appController.pickOpenFile(
                        qsTr("Select Employee Roster CSV"),
                        qsTr("CSV files (*.csv);;All files (*)"),
                        ""
                    )
                    if (path.length > 0) {
                        root.loadPreview(path)
                    }
                }
            }

            Button {
                text: qsTr("Save Template...")
                icon.name: "document-save-as"
                font.pointSize: TypeScale.body
                onClicked: {
                    const path = appController.pickSaveFile(
                        qsTr("Save CSV Roster Template"),
                        "employee_template.csv",
                        qsTr("CSV files (*.csv);;All files (*)")
                    )
                    if (path.length > 0) {
                        const res = appController.exportCsvTemplate(path)
                        root.statusMessage = res.message || ""
                    }
                }
            }
        }

        Label {
            Layout.fillWidth: true
            visible: root.statusMessage.length > 0
            text: root.statusMessage
            font.pointSize: TypeScale.caption
            color: (root.errorCount > 0 || root.hasBlockingConflicts || !root.previewOk)
                   ? Theme.errorFg
                   : Theme.readyFg
            wrapMode: Text.WordWrap
        }

        Frame {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ListView {
                anchors.fill: parent
                clip: true
                reuseItems: true
                model: appController.csvPreviewModel

                header: RowLayout {
                    width: ListView.view.width
                    spacing: 8

                    Label { Layout.preferredWidth: 50; text: qsTr("Row"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { Layout.preferredWidth: 70; text: qsTr("Action"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { Layout.preferredWidth: 80; text: qsTr("ID"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { Layout.preferredWidth: 160; text: qsTr("Name"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                    Label { Layout.fillWidth: true; text: qsTr("Note"); font.pointSize: TypeScale.caption; font.weight: Font.Medium }
                }

                delegate: RowLayout {
                    required property int rowNumber
                    required property string action
                    required property string userId
                    required property string name
                    required property string message

                    width: ListView.view.width
                    height: 28
                    spacing: 8

                    Label { Layout.preferredWidth: 50; text: String(rowNumber); font.pointSize: TypeScale.caption }
                    Label {
                        Layout.preferredWidth: 70
                        text: action
                        font.pointSize: TypeScale.caption
                        color: action === "Error" ? Theme.errorFg : root.palette.windowText
                    }
                    Label { Layout.preferredWidth: 80; text: userId; font.pointSize: TypeScale.caption; elide: Text.ElideRight }
                    Label { Layout.preferredWidth: 160; text: name; font.pointSize: TypeScale.caption; elide: Text.ElideRight }
                    Label { Layout.fillWidth: true; text: message; font.pointSize: TypeScale.caption; elide: Text.ElideRight }
                }
            }
        }
    }

    footer: DialogButtonBox {
        Button {
            text: qsTr("Cancel")
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            onClicked: root.reject()
        }

        Button {
            highlighted: true
            enabled: root.previewOk && !root.hasBlockingConflicts && root.errorCount === 0 && (root.addedCount + root.updatedCount > 0)
            text: qsTr("Import Employees")
            font.pointSize: TypeScale.body
            DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            onClicked: {
                const res = appController.commitCsv()
                if (res.ok) {
                    root.imported()
                    root.accept()
                } else {
                    root.statusMessage = res.message || qsTr("CSV import failed.")
                }
            }
        }
    }
}
