use std::{env, path::PathBuf};

fn discover_demos(out: &std::path::Path, manifest: &std::path::Path) {
    let directory = manifest.join("src/demos");
    let mut files: Vec<_> = std::fs::read_dir(&directory)
        .expect("Could not read src/demos")
        .map(|entry| entry.expect("Could not read demo entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.sort();
    let mut generated = String::new();
    let mut modules = Vec::new();
    for path in files {
        let stem = path
            .file_stem()
            .and_then(|name| name.to_str())
            .expect("Invalid demo filename");
        assert!(
            !stem.is_empty()
                && stem
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_'),
            "Demo filenames must use lowercase ASCII letters, digits, or underscores: {}",
            path.display()
        );
        let module = format!("demo_{stem}");
        generated.push_str(&format!(
            "#[path = {:?}] mod {module};\n",
            path.to_string_lossy()
        ));
        modules.push(module);
    }
    generated.push_str("fn discovered() -> Vec<Project> { vec![");
    for module in modules {
        generated.push_str(&format!("{module}::PROJECT,"));
    }
    generated.push_str("] }\n");
    std::fs::write(out.join("demo_registry.rs"), generated).expect("Could not write demo registry");
}

fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-changed=src/demos");
    println!("cargo:rerun-if-env-changed=CMAKE_PREFIX_PATH");
    println!("cargo:rerun-if-env-changed=Qt6_DIR");
    println!("cargo:rerun-if-env-changed=QMAKE");

    if env::var_os("CARGO_FEATURE_QT").is_none() {
        return;
    }

    let target = env::var("TARGET").unwrap();
    assert!(
        target.contains("windows-msvc"),
        "This starter currently targets Windows MSVC."
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    discover_demos(&out, &manifest);
    build_qt();
}

#[cfg(feature = "qt")]
fn build_qt() {
    // Respect an explicit QMAKE. Otherwise use the kit selected by the launcher.
    if env::var_os("QMAKE").is_none()
        && let Some(prefix) = env::var_os("CMAKE_PREFIX_PATH")
    {
        let qmake = PathBuf::from(prefix).join("bin/qmake.exe");
        if qmake.is_file() {
            // The build script sets this before CXX-Qt starts any worker threads.
            unsafe { env::set_var("QMAKE", qmake) };
        }
    }
    cxx_qt_build::CxxQtBuilder::new()
        .file("src/qt/event_bridge.rs")
        .cpp_file("native/qt_bridge.cpp")
        .qt_module("Gui")
        .qt_module("Widgets")
        .build();
}

#[cfg(not(feature = "qt"))]
fn build_qt() {}
