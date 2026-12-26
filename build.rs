#[cfg(feature = "qt")]
fn find_qmake() -> Option<std::path::PathBuf> {
    use std::{env, path::PathBuf, process::Command};

    // Explicit QMAKE override (from the environment or .cargo/config.toml).
    if let Ok(qmake) = env::var("QMAKE") {
        let path = PathBuf::from(&qmake);
        if path.is_file() {
            return Some(path);
        }
    }

    // QT_KIT convenience variable (used by the run scripts).
    if let Ok(kit) = env::var("QT_KIT") {
        for rel in ["bin/qmake.exe", "bin/qmake", "bin/qmake6", "bin/qmake-qt6"] {
            let path = PathBuf::from(&kit).join(rel);
            if path.is_file() {
                return Some(path);
            }
        }
    }

    // Project-local Qt kits, e.g. target/qt/6.8.3/msvc2022_64/bin/qmake.exe
    // (installed by requirements-install.bat) or .qt/6.8.3/gcc_64/bin/qmake.
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    for root in [manifest.join(".qt"), manifest.join("target/qt")] {
        let Ok(kits) = std::fs::read_dir(&root) else {
            continue;
        };
        for kit in kits.flatten() {
            for rel in [
                "bin/qmake.exe",
                "bin/qmake",
                "bin/qmake6",
                "gcc_64/bin/qmake",
                "gcc_64/bin/qmake6",
            ] {
                let candidate = kit.path().join(rel);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            // Also allow a kit directory nested one level deeper, e.g. .qt/6.8.0/msvc2022_64.
            if let Ok(inside) = std::fs::read_dir(kit.path()) {
                for sub in inside.flatten() {
                    for rel in ["bin/qmake.exe", "bin/qmake", "bin/qmake6"] {
                        let candidate = sub.path().join(rel);
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
    }

    // Fall back to qmake on PATH.
    let cmd = if cfg!(windows) { "where" } else { "which" };
    for candidate in ["qmake6", "qmake", "qmake-qt6"] {
        if Command::new(cmd)
            .arg(candidate)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(PathBuf::from(candidate));
        }
    }
    None
}

#[cfg(feature = "qt")]
fn prepare_qt_env() {
    use std::env;

    if env::var_os("CARGO_FEATURE_QT").is_none() {
        return;
    }

    let qmake = find_qmake().unwrap_or_else(|| {
        panic!(
            "\n\nQt/qmake was not found.\n\
            The cxx-qt/QML frontend needs Qt 6 with Core, Gui, Qml, Quick, QuickControls2 and QuickLayouts.\n\n\
            Fix options:\n\
            1) Run requirements-install.bat / requirements-install.sh to install a local Qt kit\n\
            2) Put a Qt kit under ./.qt or ./target/qt\n\
            3) Ensure qmake is on PATH\n\
            4) Set QMAKE to the full qmake path, then rerun cargo\n\n\
            Windows PowerShell example:\n  $env:QMAKE = 'C:/Qt/6.8.3/msvc2022_64/bin/qmake.exe'\n  cargo run\n\n\
            Diagnostics:\n  Windows: powershell -ExecutionPolicy Bypass -File scripts/doctor-windows.ps1\n  Linux/macOS: bash scripts/doctor-unix.sh\n"
        )
    });

    // Pass the discovered qmake down to cxx-qt-build / qt-build-utils.
    // Build scripts run single-threaded, so mutating the environment is safe here.
    unsafe { env::set_var("QMAKE", &qmake) };
    if let Some(bin_dir) = qmake.parent() {
        let existing = env::var_os("PATH").unwrap_or_default();
        let mut paths: Vec<_> = env::split_paths(&existing).collect();
        if !paths.iter().any(|p| p == bin_dir) {
            paths.insert(0, bin_dir.to_path_buf());
        }
        if let Ok(new_path) = env::join_paths(paths) {
            unsafe { env::set_var("PATH", new_path) };
        }
    }

    println!("cargo:rerun-if-changed=.qt");
    println!("cargo:rerun-if-env-changed=QMAKE");
    println!("cargo:rerun-if-env-changed=QT_VERSION_MAJOR");
}

#[cfg(feature = "qt")]
fn main() {
    use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

    prepare_qt_env();

    CxxQtBuilder::new_qml_module(
        QmlModule::new("com.rustcxxqt.starter")
            .version(1, 0)
            .qml_files([
                "qml/Main.qml",
                "qml/pages/Launcher.qml",
                "qml/pages/Counter.qml",
                "qml/pages/Todo.qml",
                "qml/pages/Calendar.qml",
                "qml/pages/Reactive.qml",
                "qml/pages/ReactiveApi.qml",
                "qml/components/Accordion.qml",
                "qml/components/AccordionSection.qml",
                "qml/components/ConfirmDialog.qml",
                "qml/components/ContactWizard.qml",
                "qml/examples/CounterExample.qml",
                "qml/examples/ComponentsExample.qml",
                "qml/examples/ReactiveExample.qml",
                "qml/examples/ReactiveApiExample.qml",
            ])
            // `pragma Singleton` is not auto-detected; mark it so the generated
            // qmldir contains `singleton AppTheme 1.0 ...`.
            .qml_file(QmlFile::from("qml/theme/AppTheme.qml").singleton(true))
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
        "src/bridge/reactive_api_demo.rs",
        "src/bridge/reactive_demo.rs",
        "src/bridge/todo.rs",
    ])
    .build();
}

#[cfg(not(feature = "qt"))]
fn main() {}
