import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Item {
    id: page
    signal back()
    required property TodoModel todoModel

    function focusDraft() {
        draft.forceActiveFocus();
    }

    function addTask() {
        if (page.todoModel.addTodo(draft.text)) {
            draft.clear();
        }
        draft.forceActiveFocus();
    }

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
            text: qsTr("Todo")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            text: qsTr("Add tasks and check them off as you finish.")
            color: AppTheme.textSecondary
        }

        TextField {
            id: draft
            Layout.fillWidth: true
            placeholderText: qsTr("Enter a new task…")
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: draft.activeFocus ? AppTheme.accent : AppTheme.border
            }
            onAccepted: page.addTask()
            selectByMouse: true
        }

        Button {
            Layout.alignment: Qt.AlignLeft
            text: qsTr("Add task")
            onClicked: page.addTask()
        }

        ListView {
            id: taskList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 4
            model: page.todoModel
            currentIndex: -1
            delegate: ItemDelegate {
                id: taskDelegate
                required property bool done
                required property int index
                width: ListView.view.width
                highlighted: ListView.isCurrentItem
                background: Rectangle {
                    radius: 6
                    color: taskDelegate.highlighted
                           ? AppTheme.accentSoft
                           : (taskDelegate.hovered ? AppTheme.surfaceHover : AppTheme.surface)
                    border.color: AppTheme.border
                }
                onClicked: taskList.currentIndex = index
                contentItem: RowLayout {
                    spacing: 8
                    CheckBox {
                        checked: taskDelegate.done
                        onToggled: {
                            if (checked !== taskDelegate.done) {
                                page.todoModel.setDone(taskDelegate.index, checked);
                            }
                        }
                    }
                    Label {
                        Layout.fillWidth: true
                        text: model.text
                        color: AppTheme.text
                        opacity: taskDelegate.done ? 0.55 : 1.0
                        font.strikeout: taskDelegate.done
                        elide: Text.ElideRight
                    }
                }
            }
        }

        Button {
            Layout.alignment: Qt.AlignLeft
            text: qsTr("Delete selected task")
            enabled: taskList.currentIndex >= 0 && taskList.currentIndex < page.todoModel.count
            onClicked: {
                page.todoModel.removeTodo(taskList.currentIndex);
                taskList.currentIndex = Math.min(taskList.currentIndex, page.todoModel.count - 1);
            }
        }
    }
}
