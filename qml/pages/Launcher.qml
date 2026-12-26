import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

Item {
    id: page
    signal openProject(string projectId)
    required property LauncherModel launcherModel

    function focusSearch() {
        search.forceActiveFocus();
    }

    function openSelected() {
        const index = projects.currentIndex;
        if (index >= 0 && index < launcherModel.results.length) {
            page.openProject(launcherModel.results[index].id);
        }
    }

    Connections {
        target: launcherModel
        function onResultsChanged() {
            projects.currentIndex = projects.count > 0 ? 0 : -1;
        }
    }

    Component.onCompleted: {
        projects.currentIndex = projects.count > 0 ? 0 : -1;
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 24
        spacing: 10

        Label {
            text: qsTr("Project launcher")
            font.pixelSize: 26
            font.weight: Font.DemiBold
            color: AppTheme.text
        }

        Label {
            text: qsTr("Search and open a project.")
            color: AppTheme.textSecondary
        }

        TextField {
            id: search
            Layout.fillWidth: true
            placeholderText: qsTr("Fuzzy search projects…")
            text: launcherModel.query
            color: AppTheme.text
            placeholderTextColor: AppTheme.textMuted
            background: Rectangle {
                radius: 6
                color: AppTheme.surfaceAlt
                border.color: search.activeFocus ? AppTheme.accent : AppTheme.border
            }
            onTextEdited: launcherModel.query = text
            onAccepted: page.openSelected()
            focus: true
            selectByMouse: true
        }

        Label {
            text: launcherModel.results.length === 1
                  ? qsTr("1 project")
                  : qsTr("%1 projects").arg(launcherModel.results.length)
            color: AppTheme.textSecondary
        }

        ListView {
            id: projects
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 4
            model: launcherModel.results
            currentIndex: -1
            delegate: ItemDelegate {
                id: projectDelegate
                required property var modelData
                required property int index
                width: ListView.view.width
                text: modelData.title + "  ·  " + modelData.description
                highlighted: ListView.isCurrentItem
                background: Rectangle {
                    radius: 6
                    color: projectDelegate.highlighted
                           ? AppTheme.accentSoft
                           : (projectDelegate.hovered ? AppTheme.surfaceHover : AppTheme.surface)
                    border.color: AppTheme.border
                }
                onClicked: projects.currentIndex = index
                onDoubleClicked: page.openProject(modelData.id)
            }
        }

        Button {
            Layout.alignment: Qt.AlignLeft
            text: qsTr("Open selected project")
            enabled: projects.currentIndex >= 0 && projects.currentIndex < launcherModel.results.length
            onClicked: page.openSelected()
        }
    }
}
