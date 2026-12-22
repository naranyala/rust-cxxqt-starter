import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.monograph.workspace 1.0

ApplicationWindow {
    id: window
    width: 400
    height: 260
    visible: true
    title: qsTr("Counter example")
    color: "#f5f7fb"

    CounterModel { id: counterModel }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 10

        Label {
            text: qsTr("Counter")
            font.pixelSize: 22
            font.weight: Font.DemiBold
            color: "#172554"
        }

        Label {
            text: counterModel.count
            font.pixelSize: 24
            font.weight: Font.DemiBold
            color: "#1d4ed8"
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
