#[cfg(feature = "qt")]
fn main() {
    use std::env;

    if env::var_os("CARGO_FEATURE_QT").is_none() {
        return;
    }

    use cxx_qt_build::{CxxQtBuilder, QmlModule};

    CxxQtBuilder::new_qml_module(
        QmlModule::new("com.monograph.workspace")
            .version(1, 0)
            .qml_files([
                "qml/Main.qml",
                "qml/pages/Launcher.qml",
                "qml/pages/Counter.qml",
                "qml/pages/Todo.qml",
                "qml/pages/Calendar.qml",
                "qml/components/Accordion.qml",
                "qml/components/AccordionSection.qml",
                "qml/components/ConfirmDialog.qml",
                "qml/components/ContactWizard.qml",
                "qml/examples/CounterExample.qml",
                "qml/examples/ComponentsExample.qml",
            ])
            .depend("QtQuick")
            .depend("QtQuick.Controls")
            .depend("QtQuick.Layouts"),
    )
    .qt_module("Gui")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .files([
        "src/bridge/calendar.rs",
        "src/bridge/counter.rs",
        "src/bridge/launcher.rs",
        "src/bridge/todo.rs",
    ])
    .build();
}

#[cfg(not(feature = "qt"))]
fn main() {}
