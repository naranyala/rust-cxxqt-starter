import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.monograph.workspace 1.0

ApplicationWindow {
    id: window
    width: 640
    height: 480
    visible: true
    title: qsTr("Qt Components Demo")
    color: "#f5f7fb"

    property string statusText: qsTr("No dialog or wizard submitted yet.")

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 10

        Label {
            text: qsTr("Component demos")
            font.pixelSize: 22
            font.weight: Font.DemiBold
            color: "#172554"
        }

        Label {
            text: qsTr("Expand a section to explore each control.")
            color: "#52647d"
        }

        Label {
            text: window.statusText
            color: "#1d4ed8"
            font.weight: Font.DemiBold
        }

        Accordion {
            Layout.fillWidth: true
            Layout.fillHeight: true
            exclusive: true

            AccordionSection {
                title: qsTr("Accordion")
                expanded: true
                width: parent.width
                Label {
                    Layout.fillWidth: true
                    text: qsTr("This section can be collapsed. Open another to close it.")
                    color: "#1e293b"
                    wrapMode: Text.WordWrap
                }
            }

            AccordionSection {
                title: qsTr("Modal popup")
                width: parent.width
                Label {
                    Layout.fillWidth: true
                    text: qsTr("A modal dialog blocks the parent window until it closes.")
                    color: "#1e293b"
                    wrapMode: Text.WordWrap
                }
                Button {
                    text: qsTr("Open modal popup")
                    onClicked: {
                        confirmDialog.clearFields();
                        confirmDialog.open();
                    }
                }
            }

            AccordionSection {
                title: qsTr("Form wizard")
                width: parent.width
                Label {
                    Layout.fillWidth: true
                    text: qsTr("Required fields are checked before moving to the next step.")
                    color: "#1e293b"
                    wrapMode: Text.WordWrap
                }
                Button {
                    text: qsTr("Start form wizard")
                    onClicked: {
                        wizard.clearFields();
                        wizard.open();
                    }
                }
            }
        }
    }

    ConfirmDialog {
        id: confirmDialog
        message: qsTr("Enter a note to confirm.")
        onAccepted: window.statusText = qsTr("Confirmed: %1").arg(note.trim())
        onRejected: window.statusText = qsTr("Modal canceled.")
    }

    ContactWizard {
        id: wizard
        onAccepted: window.statusText = qsTr("Submitted: %1 · %2")
            .arg(fullName.trim())
            .arg(email.trim())
        onRejected: window.statusText = qsTr("Wizard canceled.")
    }
}
