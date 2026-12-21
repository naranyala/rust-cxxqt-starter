import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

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
            color: "#172554"
        }

        Label {
            Layout.fillWidth: true
            text: wizard.step === 0
                  ? qsTr("Enter a name to continue.")
                  : (wizard.step === 1
                     ? qsTr("Enter an address such as name@example.com.")
                     : qsTr("Check your details before finishing."))
            color: "#52647d"
            wrapMode: Text.WordWrap
        }

        TextField {
            Layout.fillWidth: true
            visible: wizard.step === 0
            placeholderText: qsTr("Full name")
            text: wizard.fullName
            selectByMouse: true
            onTextEdited: {
                wizard.fullName = text;
                wizard.error = "";
            }
            onAccepted: wizard.next()
        }

        TextField {
            Layout.fillWidth: true
            visible: wizard.step === 1
            placeholderText: qsTr("Email address")
            text: wizard.email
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
            color: "#1e293b"
            wrapMode: Text.WordWrap
        }

        Label {
            Layout.fillWidth: true
            visible: wizard.error.length > 0
            text: wizard.error
            color: "#b91c1c"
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
