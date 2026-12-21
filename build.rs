use std::{env, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    let status = command
        .status()
        .expect("Could not start CMake. Install it and add it to PATH.");
    assert!(status.success(), "CMake failed: {command:?}");
}

fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-env-changed=CMAKE_PREFIX_PATH");
    println!("cargo:rerun-if-env-changed=Qt6_DIR");

    if env::var_os("CARGO_FEATURE_QT").is_none() {
        return;
    }

    let target = env::var("TARGET").unwrap();
    assert!(
        target.contains("windows-msvc"),
        "This starter currently targets Windows MSVC."
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let build = out.join("native-build");
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    run(Command::new("cmake")
        .arg("-S")
        .arg(manifest.join("native"))
        .arg("-B")
        .arg(&build)
        .arg("-DCMAKE_BUILD_TYPE=Release"));
    run(Command::new("cmake")
        .arg("--build")
        .arg(&build)
        .arg("--config")
        .arg("Release"));

    let qt_lib = std::fs::read_to_string(build.join("qt-link-dir.txt"))
        .expect("CMake did not report the Qt library directory");
    println!("cargo:rustc-link-search=native={}", build.display());
    println!("cargo:rustc-link-search=native={}", qt_lib.trim());
    println!("cargo:rustc-link-lib=static=qt_bridge");
    for lib in ["Qt6Widgets", "Qt6Gui", "Qt6Core"] {
        println!("cargo:rustc-link-lib=dylib={lib}");
    }
}
