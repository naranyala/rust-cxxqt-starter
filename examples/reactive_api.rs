use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

// Keep the library crate linked so its QML module initializers are available.
use rust_cxxqt_starter as _;

rust_cxxqt_starter::init_qt!();

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(app) = app.as_mut() {
        app.set_application_name(&QString::from("Reactive API example"));
    }
    if let Some(app) = app.as_mut() {
        app.set_organization_name(&QString::from("RustCxxQtStarter"));
    }
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(
            "qrc:/qt/qml/com/rustcxxqt/starter/qml/examples/ReactiveApiExample.qml",
        ));
    }

    let exit_code = match app.as_mut() {
        Some(app) => app.exec(),
        None => 1,
    };
    std::process::exit(exit_code);
}
