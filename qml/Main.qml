import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

import com.rustcxxqt.starter 1.0

ApplicationWindow {
    id: root
    width: 720
    height: 540
    minimumWidth: 560
    minimumHeight: 420
    visible: true
    title: qsTr("Rust cxx-qt Starter")
    color: AppTheme.window
    font.family: "Segoe UI"
    font.pixelSize: 14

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

    property string currentPage: "launcher"

    CounterModel { id: counterBackend }
    TodoModel { id: todoBackend }
    CalendarModel { id: calendarBackend }
    LauncherModel { id: launcherBackend }
    ReactiveDemoModel { id: reactiveBackend }
    ReactiveApiDemoModel { id: reactiveApiBackend }

    function goHome() {
        currentPage = "launcher";
        launcherPage.focusSearch();
    }

    function openProject(projectId) {
        if (projectId === "counter" || projectId === "todo" || projectId === "calendar"
                || projectId === "reactive" || projectId === "reactive-api") {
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
        case "reactive":
            return 4;
        case "reactive-api":
            return 5;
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

        Reactive {
            id: reactivePage
            demoModel: reactiveBackend
            onBack: root.goHome()
        }

        ReactiveApi {
            id: reactiveApiPage
            demoModel: reactiveApiBackend
            onBack: root.goHome()
        }
    }
}
