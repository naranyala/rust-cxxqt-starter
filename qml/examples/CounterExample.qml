import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

ApplicationWindow {
    id: window
    width: 400
    height: 260
    visible: true
    title: qsTr("Counter example")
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

    CounterModel { id: counterModel }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 10

        Label {
            text: qsTr("Counter")
            font.pixelSize: 22
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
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
                text: qsTr("Reset")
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
