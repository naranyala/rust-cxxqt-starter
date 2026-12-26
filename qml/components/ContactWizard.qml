import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Dialog {
    id: wizard
    property int step: 0
    property string fullName: ""
    property string email: ""
    property string error: ""

    title: qsTr("Contact form")
    modal: true
    width: 440
    height: 300
    closePolicy: Popup.CloseOnEscape

    background: Rectangle {
        radius: 8
        color: AppTheme.surface
        border.color: AppTheme.border
    }

    function isNameValid() {
        return fullName.trim().length > 0;
    }

    function isEmailValid() {
        const value = email.trim();
        const at = value.indexOf("@");
        if (at <= 0 || at !== value.lastIndexOf("@")) {
            return false;
        }
        const local = value.slice(0, at);
        const domain = value.slice(at + 1);
        return local.length > 0
            && domain.indexOf(".") > 0
            && !domain.startsWith(".")
            && !domain.endsWith(".")
            && !/\s/.test(value);
    }

    function clearFields() {
        step = 0;
        fullName = "";
        email = "";
        error = "";
    }

    function currentStepValid() {
        if (step === 0) {
            return isNameValid();
        }
        if (step === 1) {
            return isEmailValid();
        }
        return true;
    }

    function next() {
        if (step === 0 && !isNameValid()) {
            error = qsTr("Enter a name to continue.");
            return;
        }
        if (step === 1 && !isEmailValid()) {
            error = qsTr("Enter an address such as name@example.com.");
            return;
        }
        error = "";
        if (step < 2) {
            step += 1;
        } else {
            wizard.accept();
        }
    }

    function back() {
        if (step > 0) {
            step -= 1;
            error = "";
        }
    }

    contentItem: ColumnLayout {
        spacing: 10

        Label {
            Layout.fillWidth: true
            text: wizard.step === 0
                  ? qsTr("Your name")
                  : (wizard.step === 1 ? qsTr("Email address") : qsTr("Review"))
            font.pixelSize: 18
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            Layout.fillWidth: true
            text: wizard.step === 0
                  ? qsTr("Enter a name to continue.")
                  : (wizard.step === 1
                     ? qsTr("Enter an address such as name@example.com.")
                     : qsTr("Check your details before finishing."))
            color: AppTheme.textSecondary
            wrapMode: Text.WordWrap
        }

        TextField {
            id: nameInput
            Layout.fillWidth: true
            visible: wizard.step === 0
            placeholderText: qsTr("Full name")
            text: wizard.fullName
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: nameInput.activeFocus ? AppTheme.accent : AppTheme.border
            }
            selectByMouse: true
            onTextEdited: {
                wizard.fullName = text;
                wizard.error = "";
            }
            onAccepted: wizard.next()
        }

        TextField {
            id: emailInput
            Layout.fillWidth: true
            visible: wizard.step === 1
            placeholderText: qsTr("Email address")
            text: wizard.email
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: emailInput.activeFocus ? AppTheme.accent : AppTheme.border
            }
            selectByMouse: true
            onTextEdited: {
                wizard.email = text;
                wizard.error = "";
            }
            onAccepted: wizard.next()
        }

        Label {
            Layout.fillWidth: true
            visible: wizard.step === 2
            text: qsTr("Name: %1\nEmail: %2")
                  .arg(wizard.fullName.trim())
                  .arg(wizard.email.trim())
            color: AppTheme.text
            wrapMode: Text.WordWrap
        }

        Label {
            Layout.fillWidth: true
            visible: wizard.error.length > 0
            text: wizard.error
            color: AppTheme.danger
            wrapMode: Text.WordWrap
        }

        Item {
            Layout.fillHeight: true
        }
    }

    footer: RowLayout {
        spacing: 8
        Item {
            Layout.fillWidth: true
        }
        Button {
            text: qsTr("Cancel")
            onClicked: wizard.reject()
        }
        Button {
            text: qsTr("Back")
            visible: wizard.step > 0
            onClicked: wizard.back()
        }
        Button {
            text: wizard.step === 2 ? qsTr("Finish") : qsTr("Next")
            enabled: wizard.currentStepValid()
            onClicked: wizard.next()
        }
    }
}
