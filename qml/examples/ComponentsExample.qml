import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

ApplicationWindow {
    id: window
    width: 640
    height: 480
    visible: true
    title: qsTr("Qt Components Demo")
    color: AppTheme.window

    palette.window: AppTheme.window
    palette.windowText: AppTheme.text
    palette.base: AppTheme.surfaceAlt
    palette.alternateBase: AppTheme.surfaceHover
    palette.text: AppTheme.text
    palette.toolTipBase: AppTheme.surfaceAlt
    palette.toolTipText: AppTheme.text
    palette.button: AppTheme.surfaceAlt
    palette.buttonText: AppTheme.text
    palette.brightText: AppTheme.text
    palette.light: AppTheme.surfaceHover
    palette.midlight: AppTheme.border
    palette.dark: AppTheme.border
    palette.mid: AppTheme.border
    palette.shadow: "#05080f"
    palette.highlight: AppTheme.accent
    palette.highlightedText: AppTheme.textOnAccent
    palette.link: AppTheme.accentHover
    palette.linkVisited: AppTheme.accent
    palette.placeholderText: AppTheme.textMuted
    palette.accent: AppTheme.accent

    property string statusText: qsTr("No dialog or wizard submitted yet.")

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 10

        Label {
            text: qsTr("Component demos")
            font.pixelSize: 22
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            text: qsTr("Expand a section to explore each control.")
            color: AppTheme.textSecondary
        }

        Label {
            text: window.statusText
            color: AppTheme.accentHover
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
                    color: AppTheme.text
                    wrapMode: Text.WordWrap
                }
            }

            AccordionSection {
                title: qsTr("Modal popup")
                width: parent.width
                Label {
                    Layout.fillWidth: true
                    text: qsTr("A modal dialog blocks the parent window until it closes.")
                    color: AppTheme.text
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
                    color: AppTheme.text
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
