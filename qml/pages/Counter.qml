import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Item {
    id: page
    signal back()
    required property CounterModel counterModel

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
            text: qsTr("Counter")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            text: qsTr("Track a number. Changes are saved automatically.")
            color: AppTheme.textSecondary
        }

        Label {
            Layout.topMargin: 12
            text: counterModel.count
            font.pixelSize: 24
            font.weight: Font.DemiBold
            color: AppTheme.accentHover
        }

        RowLayout {
            spacing: 8
            Button {
                text: qsTr("Increment")
                onClicked: counterModel.increment()
            }
            Button {
                text: qsTr("Decrement")
                onClicked: counterModel.decrement()
            }
            Button {
                text: qsTr("Reset to zero")
                onClicked: counterModel.reset()
            }
        }

        RowLayout {
            spacing: 8
            Button {
                text: qsTr("Undo")
                enabled: counterModel.canUndo
                onClicked: counterModel.undo()
            }
            Button {
                text: qsTr("Redo")
                enabled: counterModel.canRedo
                onClicked: counterModel.redo()
            }
        }

        Item {
            Layout.fillHeight: true
        }
    }
}
