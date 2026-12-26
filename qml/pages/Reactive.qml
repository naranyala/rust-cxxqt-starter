import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Item {
    id: page
    signal back()
    required property ReactiveDemoModel demoModel

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 10

        Button {
            Layout.alignment: Qt.AlignLeft
            text: qsTr("← Back to launcher")
            onClicked: page.back()
        }

        Label {
            text: qsTr("Signals -> Computed -> Effect")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            text: qsTr("A derived full name feeds an effect; batching keeps the effect at one run.")
            color: AppTheme.textSecondary
        }

        TextField {
            id: firstField
            Layout.fillWidth: true
            placeholderText: qsTr("First name")
            text: "Ada"
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: firstField.activeFocus ? AppTheme.accent : AppTheme.border
            }
        }

        TextField {
            id: lastField
            Layout.fillWidth: true
            placeholderText: qsTr("Last name")
            text: "Lovelace"
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: lastField.activeFocus ? AppTheme.accent : AppTheme.border
            }
        }

        RowLayout {
            spacing: 8
            Button {
                text: qsTr("Set first")
                onClicked: page.demoModel.setFirst(firstField.text)
            }
            Button {
                text: qsTr("Set last")
                onClicked: page.demoModel.setLast(lastField.text)
            }
            Button {
                text: qsTr("Batch update")
                onClicked: page.demoModel.batchUpdate(firstField.text, lastField.text)
            }
        }

        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: 100
            radius: 8
            color: AppTheme.surface
            border.color: AppTheme.border

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 12
                spacing: 4

                Label {
                    text: page.demoModel.fullName
                    font.pixelSize: 18
                    font.weight: Font.DemiBold
                    color: AppTheme.accentHover
                }
                Label {
                    text: qsTr("Effect status: %1").arg(page.demoModel.status)
                    color: AppTheme.text
                }
                Label {
                    text: qsTr("Effect runs: %1 | Computed runs: %2 | Edges: %3")
                        .arg(page.demoModel.effectRuns)
                        .arg(page.demoModel.computedRuns)
                        .arg(page.demoModel.graphEdges)
                    font.pixelSize: 12
                    color: AppTheme.textMuted
                }
            }
        }

        Label {
            text: qsTr("Batch update changes both signals inside one Runtime::batch, so the effect runs once.")
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            font.pixelSize: 12
            color: AppTheme.textMuted
        }

        Item {
            Layout.fillHeight: true
        }
    }
}
