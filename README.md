# Monograph Rust Qt

A Windows desktop application starter built with Rust and Qt 6 Widgets. The
example window displays a counter and an **Increment** button. Clicking the
button updates the counter through a Rust callback.

## How it works

Rust defines the window layout and handles button clicks in
[`src/main.rs`](src/main.rs). A small C++ bridge in
[`native/qt_bridge.cpp`](native/qt_bridge.cpp) exposes Qt Widgets functions
through a C-compatible interface. Cargo runs [`build.rs`](build.rs), which
invokes CMake to compile the bridge and locate the Qt libraries.

## Requirements

* Windows with the x64 MSVC Rust toolchain (`x86_64-pc-windows-msvc`).
* Visual Studio 2022 or Build Tools for Visual Studio 2022 with the
  **Desktop development with C++** workload and Windows SDK.
* CMake 3.21 or newer, available on PATH.
* Qt 6 with the **MSVC 2022 64-bit** kit, including Qt Widgets and development
  libraries. Install it using the [Qt installer](https://www.qt.io/download).
* Cargo and Rust installed through [rustup](https://rustup.rs/).

The Rust target, Qt kit, and C++ compiler must use compatible architectures
and toolchains.

## Build and run

Open an x64 Visual Studio Developer PowerShell in the project directory.
Set the Qt kit path to your installed version.

```powershell
$env:CMAKE_PREFIX_PATH = 'C:\\Qt\\6.8.3\\msvc2022_64'
$env:PATH = "$env:CMAKE_PREFIX_PATH\\bin;$env:PATH"
cargo run
```

If CMake is installed with Visual Studio Build Tools and is missing from PATH,
add its directory in the same session. Adjust the path for your installation.

```powershell
$env:PATH = "C:\\Program Files (x86)\\Microsoft Visual Studio\\2022\\BuildTools\\Common7\\IDE\\CommonExtensions\\Microsoft\\CMake\\CMake\\bin;$env:PATH"
```

The Qt `bin` directory supplies the runtime DLLs. If the application reports
that the Windows platform plugin cannot be loaded, check that the matching
kit contains `plugins/platforms/qwindows.dll`.

## Development

```powershell
cargo fmt --check
cargo build
cargo test
```

## Project structure

| Path | Purpose |
| --- | --- |
| [`src/main.rs`](src/main.rs) | Window setup and Rust callbacks |
| [`native/qt_bridge.cpp`](native/qt_bridge.cpp) | Qt Widgets C interface |
| [`native/CMakeLists.txt`](native/CMakeLists.txt) | Native bridge build |
| [`build.rs`](build.rs) | Cargo and CMake integration |
| [`Cargo.toml`](Cargo.toml) | Rust package manifest |

## Distribution

Build with `cargo build --release`. Use the matching Qt kit's `windeployqt`
tool to collect Qt runtime dependencies for the executable in `target/release`.
Review the [Qt licensing terms](https://www.qt.io/licensing/) before distributing.

## Scope

The starter currently targets Windows MSVC. Qt and CMake are native
prerequisites and are installed separately from Cargo.
