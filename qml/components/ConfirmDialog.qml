import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Dialog {
    id: dialog
    property string message: ""
    property alias note: noteInput.text
    property string placeholder: qsTr("Your note")

    title: qsTr("Confirm a note")
    modal: true
    width: 400
    height: 220
    standardButtons: Dialog.Ok | Dialog.Cancel

    background: Rectangle {
        radius: 8
        color: AppTheme.surface
        border.color: AppTheme.border
    }

    function clearFields() {
        note = "";
    }

    contentItem: ColumnLayout {
        spacing: 10

        Label {
            Layout.fillWidth: true
            text: dialog.message
            wrapMode: Text.WordWrap
            color: AppTheme.text
            font.pixelSize: 16
            font.weight: Font.DemiBold
        }

        TextField {
            id: noteInput
            Layout.fillWidth: true
            placeholderText: dialog.placeholder
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: noteInput.activeFocus ? AppTheme.accent : AppTheme.border
            }
            selectByMouse: true
        }
    }
}
