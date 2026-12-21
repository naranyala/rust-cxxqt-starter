# Monograph Rust Qt

A Windows desktop workspace and reusable Rust API for Qt 6 Widgets.
The launcher discovers every demo module in `src/demos/`. It includes the
counter, todo list, monthly calendar, accordion, modal popup, and form wizard.
Standalone examples also demonstrate the widget API and composite controls.

## Quick start

Install the prerequisites below, then run the installer from the project root.

```powershell
.\requirements-install.bat
.\run.bat
```

Git Bash on Windows can use the same workflow.

```bash
bash requirements-install.sh
bash run.sh
```

The installer downloads a project-local Qt kit and fetches locked Cargo
dependencies. The launch scripts rebuild changed sources before opening the
main app.

### Prerequisites

* Windows x64 and the Rust `x86_64-pc-windows-msvc` toolchain with Cargo.
* Visual Studio 2022 or Build Tools for Visual Studio 2022 with Desktop
  development with C++ and the Windows SDK.
* CMake 3.21 or newer on PATH, or the Visual Studio Build Tools CMake component.
* Python 3 with `venv` to download Qt when the local kit is absent.
* Internet access for the installer and first Cargo dependency download.

The installer places Qt 6.8.3 MSVC x64 under `target/qt/`. Qt and the Rust
toolchain must match the architecture and compiler. The native bridge currently
targets Windows MSVC.

## Build manually

Open an x64 Visual Studio Developer PowerShell in the repository. For the
project-local kit, set the Qt path and run Cargo.

```powershell
$env:CMAKE_PREFIX_PATH = "$PWD\target\qt\6.8.3\msvc2022_64"
$env:PATH = "$env:CMAKE_PREFIX_PATH\bin;$env:PATH"
cargo run --locked --bin monograph_rust_qt
```

For an existing Qt installation, point to its MSVC x64 kit instead.
The launcher scripts also accept `QT_KIT`, which takes precedence over
`CMAKE_PREFIX_PATH` and the project-local kit.

```powershell
$env:QT_KIT = 'C:\Qt\6.8.3\msvc2022_64'
.\run.bat
```

If the Visual Studio Build Tools copy of CMake is missing from PATH, add it
to the current session.

```powershell
$env:PATH = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin;$env:PATH"
cmake --version
```

## Desktop workspace

Type in the launcher search field to rank projects by fuzzy matching.
Select a result and choose **Open selected project**, or press Enter in the
search field. Use **Back to launcher** or Escape to return.

| Project | Controls |
| --- | --- |
| Counter | Increment, decrement, reset, undo, and redo |
| Todo | Add tasks, check them off, and delete the selected task |
| Monthly Calendar | Browse months and select a date |

Counter values, tasks, and the selected date are saved in the application
configuration directory as `settings.json`. Undo and redo history lasts for the
current session.

### Add a launcher demo

Create a lowercase Rust file such as `src/demos/greeting.rs`. Export a
`PROJECT` descriptor and provide its build function. Cargo discovers the file
automatically on the next build.

```rust
use crate::launcher::Project;
use monograph_rust_qt::qt::{Container, LabelRole, Window};

pub const PROJECT: Project = Project {
    title: "Greeting",
    description: "Display a greeting.",
    order: 70,
    build,
};

fn build(_: Window, page: Container) {
    let message = page.label("Hello", LabelRole::Value);
    page.button("Greet", move || message.set_text("Hello from Rust"));
    page.stretch();
}
```

The launcher adds the heading and back navigation, builds the page on first
open, and retains it for the rest of the session. Entries are sorted by
`order` and title. Search includes titles and descriptions. Files under
`examples/` remain standalone Cargo examples and are not scanned.

## Run the examples

```powershell
cargo run --example counter
cargo run --example components
```

The components example contains an exclusive accordion, a modal note dialog,
and a three-step contact form wizard. The wizard checks the name and basic
email format before allowing progression.

## Qt API examples

The public `monograph_rust_qt::qt` module provides typed widget handles and Rust
callbacks. Run Qt on the main thread. Handles belong to the window and expire
when `qt::run` returns.

### Window and controls

This complete example creates a counter with a horizontal control row.

```rust
use monograph_rust_qt::qt::{self, LabelRole};
use std::{cell::Cell, rc::Rc};

fn main() {
    let exit_code = qt::run("Counter", 400, 260, |window| {
        let page = window.page();
        page.label("Counter", LabelRole::Heading);
        let value = page.label("0", LabelRole::Value);
        let count = Rc::new(Cell::new(0_u64));
        let row = page.row();

        let increment = Rc::clone(&count);
        row.button("Increment", move || {
            increment.set(increment.get().saturating_add(1));
            value.set_text(&increment.get().to_string());
        });
        row.button("Reset", move || {
            count.set(0);
            value.set_text("0");
        });
        page.stretch();
        window.show(page);
    });
    std::process::exit(exit_code);
}
```

### Text inputs and lists

An input reports changes and submits on Enter. A list reports the activated
row or checkbox changes for checkable lists.

```rust
use monograph_rust_qt::qt::{Container, LabelRole, ListMode};

fn add_task_controls(page: Container) {
    let status = page.label("Select a task", LabelRole::Muted);
    let tasks = page.list(ListMode::Checkable, move |event| {
        status.set_text(&format!("Task {} checked: {:?}", event.row, event.checked));
    });
    tasks.add("Read project notes", false);
    tasks.add("Review the calendar", true);
    page.input("Type here", |text| log::info!("Input: {text}"), || {});
}
```

### Accordion and modal dialog

Sections can be independently expanded when `exclusive` is false.
The dialog returns true after acceptance and false after cancellation.

```rust
use monograph_rust_qt::qt::{Container, LabelRole, Window};

fn add_dialog_controls(window: Window, page: Container) {
    let accordion = page.accordion(true);
    let section = accordion.section("Preferences", true);
    let status = section.label("Waiting", LabelRole::Muted);

    let dialog = window.dialog("Confirm", 380, 180);
    let body = dialog.body();
    body.label("Continue with this action?", LabelRole::Normal);
    let buttons = body.row();
    buttons.button("Confirm", move || dialog.accept());
    buttons.button("Cancel", move || dialog.reject());

    section.button("Open dialog", move || {
        status.set_text(if dialog.exec() { "Confirmed" } else { "Canceled" });
    });
}
```

### Validated wizard

Each step receives a validator called when advancing or finishing. The
following function adds a two-step wizard to an existing page.

```rust
use monograph_rust_qt::qt::{Container, LabelRole, Window};
use std::{cell::RefCell, rc::Rc};

fn add_wizard(window: Window, page: Container) {
    let wizard = window.wizard("Name form");
    let name = Rc::new(RefCell::new(String::new()));
    let validation = Rc::clone(&name);
    let first = wizard.page("Name", "Enter your name.", move || {
        !validation.borrow().trim().is_empty()
    });
    first.input("Full name", move |text| *name.borrow_mut() = text, || {});
    wizard.page("Review", "Finish to submit the form.", || true)
        .label("Your name is ready for submission.", LabelRole::Normal);

    let status = page.label("Not submitted", LabelRole::Muted);
    page.button("Open wizard", move || {
        status.set_text(if wizard.exec() { "Submitted" } else { "Canceled" });
    });
}
```

## Shared utilities

### JSON persistence

`JsonStore<T>` loads a default value when the file is absent and replaces the
file through a temporary file when saving.

```rust
use monograph_rust_qt::utilities::{config_path, JsonStore};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
struct Preferences {
    theme: String,
}

fn main() -> anyhow::Result<()> {
    let path = config_path("com", "Example", "My Desktop App", "preferences.json")?;
    let store = JsonStore::<Preferences>::new(path);
    let mut preferences = store.load()?;
    preferences.theme = "light".into();
    store.save(&preferences)?;
    Ok(())
}
```

### Fuzzy search and history

```rust
use monograph_rust_qt::utilities::{fuzzy_rank, History};

let projects = ["Counter", "Todo", "Monthly Calendar"];
let matches = fuzzy_rank("cal", &projects, |name| *name);
assert_eq!(projects[matches[0]], "Monthly Calendar");

let mut history = History::new(0, 50);
history.record(1);
assert!(history.undo());
assert_eq!(*history.current(), 0);
assert!(history.redo());
```

The utilities can be tested without building the native Qt bridge.

```powershell
cargo test --no-default-features --lib
```

## Project layout

| Path | Purpose |
| --- | --- |
| [`src/main.rs`](src/main.rs) | Workspace pages and event handlers |
| [`src/launcher.rs`](src/launcher.rs) | Project catalog and search |
| [`src/demos/`](src/demos/) | Automatically discovered launcher demos |
| [`src/settings.rs`](src/settings.rs) | Workspace settings model |
| [`src/qt.rs`](src/qt.rs) | Typed Qt Widgets API |
| [`src/qt/ffi.rs`](src/qt/ffi.rs) | Private C interface declarations |
| [`src/utilities.rs`](src/utilities.rs) | JSON storage, search, and history |
| [`native/qt_bridge.cpp`](native/qt_bridge.cpp) | Qt Widgets C++ bridge |
| [`native/CMakeLists.txt`](native/CMakeLists.txt) | Native build configuration |
| [`build.rs`](build.rs) | Demo discovery and Cargo/CMake integration |
| [`examples/`](examples/) | Standalone demos |

The default `qt` Cargo feature enables the bridge. Disable default features
when using the utility library without Qt.

## Development checks

```powershell
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps
```

Set `RUST_LOG=info` to change the log level. The default is `warn`.
If settings cannot be read, the app runs with defaults and leaves the
existing file untouched.

## Release distribution

Build the release executable and deploy the matching Qt runtime with the
kit's `windeployqt`.

```powershell
cargo build --release --locked
& "$env:CMAKE_PREFIX_PATH\bin\windeployqt.exe" --release target\release\monograph_rust_qt.exe
```

Review the [Qt licensing terms](https://www.qt.io/licensing/) before
distributing the application.
