# Monograph Rust Qt

A desktop workspace built with Rust, [cxx-qt](https://github.com/KDAB/cxx-qt)
0.10.x, and QML/Qt Quick. Rust owns application state, persistence, and list
models as `QObject`s; QML owns layout, styling, navigation, dialogs, and
keyboard handling. There is no C++ Widgets layer and no hand-written C FFI.

The main window opens a launcher, counter, todo list, and monthly calendar.
Standalone examples demonstrate a cxx-qt model and reusable QML components.

## Quick start

### Linux / macOS

From the project root:

```bash
./requirements-install.sh
./run.sh
```

`requirements-install.sh` installs a project-local Qt 6.8.3 GCC kit into
`target/qt/` using `aqtinstall` (`linux_gcc_64`, `qtbase`, `icu`,
`qtdeclarative`) when no kit is present, then runs `cargo fetch --locked`.

`run.sh` discovers `qmake` from `QMAKE`, `QT_KIT`, the project-local kit, or
system locations, exports the Qt environment derived from `qmake -query`,
builds the binary when sources are newer, and launches it. On Wayland sessions
it automatically falls back to `xcb` (XWayland) when the selected Qt kit has no
Wayland platform plugin, and on Linux xcb it preloads the `libxkbcommon.so.0`
matching `libxkbcommon-x11` if a shadowed copy would otherwise crash Qt at
startup. Set `QT_QPA_PLATFORM` explicitly to override platform selection.

### Windows

```powershell
.\requirements-install.bat
.\run.bat
```

From Git Bash on Windows, `bash requirements-install.sh` and `bash run.sh`
delegate to those batch scripts.

`requirements-install.bat` downloads a project-local Qt 6.8.3 MSVC x64 kit
into `target/qt/` with the `qtbase` and `qtdeclarative` archives, then runs
`cargo fetch --locked`. `run.bat` sets `QMAKE`, adds the Qt `bin` directory to
`PATH`, sets `QT_VERSION_MAJOR=6`, and launches the binary with
`cargo run --locked`.

### Prerequisites

* Rust toolchain with Cargo matching the target platform (GCC on Linux,
  `x86_64-pc-windows-msvc` on Windows).
* Python 3 with `venv` for the Qt installer on Linux, or on Windows when the
  local kit is absent.
* Internet access for the installer and the initial Cargo download.
* On Windows: Visual Studio 2022 or Build Tools for Visual Studio 2022 with
  Desktop development with C++ and the Windows SDK.

Qt 6.8.x must provide Core, Gui, Qml, Quick, Quick Controls 2, and Quick
Layouts. The local kit includes these through `qtdeclarative`. Qt and the Rust
toolchain must match architecture and compiler. CMake is **not** required: the
static QML module and the cxx-qt bridge are built by Cargo through
`cxx-qt-build`, which locates Qt via `QMAKE`.

On Linux or macOS, a system Qt 6.8.x development kit with the same modules can
also be used by setting `QMAKE` or `QT_KIT`.

## Manual build

From an x64 Visual Studio Developer PowerShell in the repository:

```powershell
$env:QMAKE = "$PWD\target\qt\6.8.3\msvc2022_64\bin\qmake.exe"
$env:PATH = "$PWD\target\qt\6.8.3\msvc2022_64\bin;$env:PATH"
$env:QT_VERSION_MAJOR = "6"
cargo run --locked --bin monograph_rust_qt
```

For an existing Qt kit, set `QMAKE` directly or pass `QT_KIT` to `run.bat` /
`run.sh`:

```powershell
$env:QT_KIT = 'C:\Qt\6.8.3\msvc2022_64'
.\run.bat
```

On other platforms:

```bash
export QMAKE=/path/to/Qt/6.8.3/gcc_64/bin/qmake
export QT_VERSION_MAJOR=6
export PATH="$(dirname "$QMAKE"):$PATH"
cargo run --locked --bin monograph_rust_qt
```

The QML files are compiled into the `com.monograph.workspace` module and loaded
from the resource URL
`qrc:/qt/qml/com/monograph/workspace/qml/Main.qml`; they do not need to be
deployed beside the executable.

## Desktop workspace

Type in the launcher search field to rank projects by fuzzy matching. Select a
result and choose **Open selected project**, or press Enter in the search
field. Use **Back to launcher** or Escape to return.

| Project | Controls |
| --- | --- |
| Counter | Increment, decrement, reset, undo, and redo |
| Todo | Add tasks, check them off, and delete the selected task |
| Monthly Calendar | Browse months and select a date |

Counter values, todo items, and the selected date are stored in
`settings.json` under the platform configuration directory derived from
`config_path("com", "Monograph", "Monograph Rust Qt", "settings.json")`. The
schema and path are unchanged from the previous Widgets build. Undo and redo
history lasts for the current session only.

Each model owns a `SettingsStore` and reloads the file before saving only its
own fields. If the file is missing, defaults are used and a new file is created
on the first change. If the file is unreadable or contains invalid JSON, the
app starts with defaults, logs a warning, and leaves the existing file
untouched.

## Run the examples

```powershell
cargo run --example counter
cargo run --example components
```

The counter example renders `CounterModel` in a QML view. The components
example contains an accordion with exclusive and non-exclusive modes, a modal
note dialog, and a three-step contact form wizard. The wizard validates the
name and basic email format before advancing or finishing.

## Architecture

| Path | Purpose |
| --- | --- |
| [`src/app/`](src/app/) | Qt-free domain logic: counter history, todo state, calendar validation, launcher search, and settings schema |
| [`src/bridge/`](src/bridge/) | cxx-qt `QObject` models and the shared `SettingsStore` helper |
| [`qml/`](qml/) | Qt Quick views, reusable components, and example views |
| [`src/lib.rs`](src/lib.rs) | Qt feature gates and the `init_qt!` initializer macro |
| [`src/main.rs`](src/main.rs) | Thin `QGuiApplication` and `QQmlApplicationEngine` entry point |
| [`build.rs`](build.rs) | Cargo-only cxx-qt build and QML module registration |
| [`examples/`](examples/) | Standalone cxx-qt and QML demos |
| [`TODOS.md`](TODOS.md) | Migration checklist and verification notes |

The default `qt` feature enables `cxx`, `cxx-qt`, `cxx-qt-lib`, and the optional
`cxx-qt-build` build dependency. Disable default features to build and test the
domain layer without Qt:

```bash
cargo test --no-default-features --lib
```

`build.rs` creates one static QML module named `com.monograph.workspace`
version 1.0. It registers every file under `qml/`, declares dependencies on
Qt Quick, Qt Quick Controls, and Qt Quick Layouts, compiles each
`#[cxx_qt::bridge]` source, and returns early when the `qt` feature is absent.

Every Qt binary loads the initializers at crate root:

```rust
use monograph_rust_qt as _;

monograph_rust_qt::init_qt!();
```

`init_qt!()` references the cxx-qt, cxx-qt-lib, crate, and QML module
initializers with `#[used]` statics. This keeps them linked into normal
binaries and test harnesses, which replace `main()` and would otherwise drop
the static constructors that register the QML types.

### Rust models

`CounterModel` exposes `count` plus read-only `canUndo` and `canRedo`
properties and the `increment`, `decrement`, `reset`, `undo`, and `redo`
invokables. The derived enable states use explicit change signals:

```rust
#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i64, count)]
        #[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = can_undo_changed)]
        #[qproperty(bool, can_redo, cxx_name = "canRedo", READ, NOTIFY = can_redo_changed)]
        type CounterModel = super::CounterModelRust;

        #[qsignal]
        #[cxx_name = "canUndoChanged"]
        fn can_undo_changed(self: Pin<&mut CounterModel>);

        #[qinvokable]
        fn increment(self: Pin<&mut CounterModel>);
    }
}
```

QML binds to those properties and calls the invokables directly:

```qml
import com.monograph.workspace 1.0

CounterModel { id: counterModel }

Label { text: counterModel.count }
Button {
    text: qsTr("Increment")
    onClicked: counterModel.increment()
}
Button {
    text: qsTr("Undo")
    enabled: counterModel.canUndo
    onClicked: counterModel.undo()
}
```

`TodoModel` derives from `QAbstractListModel`, exposes `text` and `done` roles,
and provides `addTodo`, `removeTodo`, and `setDone`. Row insertion, removal, and
`dataChanged` notifications are emitted from Rust. `CalendarModel` validates
ISO dates in `setSelectedDate` and saves only real changes. `LauncherModel`
turns the query into a `QVariantList` of `{ id, title, description }` maps for
QML delegates; navigation remains QML-owned, so no global handle table is
needed.

### Qt-free utilities

The `utilities` module provides `config_path`, an atomic typed `JsonStore<T>`,
`fuzzy_rank`, and a bounded `History<T>`. They are usable without the `qt`
feature:

```rust
use monograph_rust_qt::utilities::{History, fuzzy_rank};

let projects = ["Counter", "Todo", "Monthly Calendar"];
let matches = fuzzy_rank("cal", &projects, |name| *name);
assert_eq!(projects[matches[0]], "Monthly Calendar");

let mut history = History::new(0, 50);
history.record(1);
assert!(history.undo());
assert_eq!(*history.current(), 0);
assert!(history.redo());
```

## Development checks

Qt-enabled checks need `QMAKE` and the matching Qt development kit. The
`--no-default-features` check is Qt-free.

```bash
cargo fmt --all -- --check
cargo test --all-targets
cargo test --no-default-features --lib
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

For headless smoke tests on Linux, use the software renderer:

```bash
export QT_QPA_PLATFORM=offscreen
export QT_QUICK_BACKEND=software
cargo run --bin monograph_rust_qt
```

Set `RUST_LOG=info` to change the log level. The default is `warn`.

## Release distribution

Build the release executable and deploy the matching Qt runtime with the
kit's `windeployqt`. Point `--qmldir` at the QML source directory so the
Qt Quick Controls and Layouts QML modules required at runtime are detected.
The app's own QML module is compiled into the executable as a static plugin
and resources.

```powershell
cargo build --release --locked
& "$env:QT_KIT\bin\windeployqt.exe" --release --qmldir qml target\release\monograph_rust_qt.exe
```

If `windeployqt` is not found next to `qmake`, run it from the Qt kit's `bin`
directory. Verify that the deployed directory includes the Qt Quick Controls
and Qt Quick Layouts QML modules before distributing.

Qt Quick Controls 2 is available under LGPLv3, GPLv3, or a commercial Qt
license depending on the Qt distribution and terms. Review the
[Qt licensing terms](https://www.qt.io/licensing/) before distributing.
