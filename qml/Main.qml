import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.monograph.workspace 1.0

ApplicationWindow {
    id: root
    width: 720
    height: 540
    minimumWidth: 560
    minimumHeight: 420
    visible: true
    title: qsTr("Monograph Workspace")
    color: "#f5f7fb"
    font.family: "Segoe UI"
    font.pixelSize: 14

    property string currentPage: "launcher"

    CounterModel { id: counterBackend }
    TodoModel { id: todoBackend }
    CalendarModel { id: calendarBackend }
    LauncherModel { id: launcherBackend }

    function goHome() {
        currentPage = "launcher";
        launcherPage.focusSearch();
    }

    function openProject(projectId) {
        if (projectId === "counter" || projectId === "todo" || projectId === "calendar") {
            currentPage = projectId;
            if (projectId === "todo") {
                todoPage.focusDraft();
            }
        }
    }

    function pageIndex(page) {
        switch (page) {
        case "counter":
            return 1;
        case "todo":
            return 2;
        case "calendar":
            return 3;
        default:
            return 0;
        }
    }

    Shortcut {
        sequence: "Escape"
        onActivated: root.goHome()
    }

    StackLayout {
        anchors.fill: parent
        currentIndex: root.pageIndex(root.currentPage)

        Launcher {
            id: launcherPage
            launcherModel: launcherBackend
            onOpenProject: projectId => root.openProject(projectId)
        }

        Counter {
            id: counterPage
            counterModel: counterBackend
            onBack: root.goHome()
        }

        Todo {
            id: todoPage
            todoModel: todoBackend
            onBack: root.goHome()
        }

        Calendar {
            id: calendarPage
            calendarModel: calendarBackend
            onBack: root.goHome()
        }
    }
}
