import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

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

    function clearFields() {
        note = "";
    }

    contentItem: ColumnLayout {
        spacing: 10

        Label {
            Layout.fillWidth: true
            text: dialog.message
            wrapMode: Text.WordWrap
            color: "#172554"
            font.pixelSize: 16
            font.weight: Font.DemiBold
        }

        TextField {
            id: noteInput
            Layout.fillWidth: true
            placeholderText: dialog.placeholder
            selectByMouse: true
        }
    }
}
