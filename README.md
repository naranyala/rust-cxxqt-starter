# Rust cxx-qt Starter

A runnable, Cargo-only starter for building Qt 6 / QML applications with
[cxx-qt](https://github.com/KDAB/cxx-qt) 0.10 and Rust.

Rust owns application state, validation, persistence, and `QObject` models.
QML owns layout, styling, navigation, dialogs, and keyboard handling. There is
no CMake, no hand-written C++ Widgets layer, and no manual C FFI: `cxx-qt-build`
compiles the Rust bridges and registers the QML files into one static QML
module.

The demo window opens a launcher with five projects — counter, todo, monthly
calendar, a signal-reactivity demo, and the extended reactive-API showcase —
all driven by a Qt-free signal-based reactivity runtime. Three standalone
examples demonstrate a single-model view, reusable QML components, and the
reactive graph in isolation.

## Project identifiers

| Thing | Value |
| --- | --- |
| Crate / binary | `rust_cxxqt_starter` |
| QML module | `com.rustcxxqt.starter` version `1.0` |
| Main QML URL | `qrc:/qt/qml/com/rustcxxqt/starter/qml/Main.qml` |
| Settings file | `config_path("com", "RustCxxQtStarter", "Rust cxx-qt Starter", "settings.json")` |

The cxx-qt initializer macro `init_qt!()` in [`src/lib.rs`](src/lib.rs) pins the
generated crate and QML-module initializer symbols so static Qt/QML resources
survive linking in both the main binary and test harnesses.

## Architecture

```text
QML views (qml/)
  properties, signals, invokables
        │
        ▼
cxx-qt bridges (src/bridge/)   #[cxx_qt::bridge] QObject / QAbstractListModel
  QString/QVariant conversion, signal emission, model notifications
        │
        ▼
Qt-free domain (src/app/, src/utilities.rs)  +  reactive graph (src/reactive/)
  state transitions, validation, undo/redo, fuzzy search, atomic JSON
  Signal / Computed / Effect, batching, automatic dependency tracking
        │
        ▼
settings.json  (merged per-field by SettingsStore)
```

Every mutation follows the same path:

1. QML calls an invokable or writes a writable property.
2. The bridge converts/validates at the Qt boundary and calls the domain layer
   (or writes a `Signal` in the reactive graph).
3. The domain returns whether the state actually changed; the reactive runtime
   recomputes affected `Computed` nodes and runs `Effect`s once per batch.
4. The bridge updates Qt-facing state, emits only the signals that changed, and
   persists only the affected field through `SettingsStore`.

The domain layer in `src/app/`, `src/utilities.rs`, and `src/reactive/` has no Qt
dependency and passes `cargo test --no-default-features`.

## Quick start

### Windows (MSVC)

Install the prerequisites below, then from the project root:

```powershell
.\requirements-install.bat
.\run.bat
```

`requirements-install.bat` downloads a project-local Qt 6.8.3 MSVC x64 kit into
`target/qt/` (`qtbase`, `icu`, `qtdeclarative`), bootstraps a local Python +
`aqtinstall` under `target/qt-tools/` if needed, and runs `cargo fetch --locked`.

`run.bat` delegates to [`scripts/run-windows.ps1`](scripts/run-windows.ps1),
which loads the MSVC environment, discovers `qmake`, exports Qt plugin/QML
paths, adds Qt's `bin` directory (and `System32\downlevel` when needed) to
`PATH`, and runs `cargo run --locked --bin rust_cxxqt_starter`.

The same workflow also works from Git Bash via `bash requirements-install.sh`
and `bash run.sh`.

Prerequisites:

* Windows x64 and the `x86_64-pc-windows-msvc` Rust toolchain.
* Visual Studio 2022 or Build Tools for Visual Studio 2022 with Desktop
  development with C++ and the Windows SDK.
* Internet access for the Qt installer and initial Cargo download.
* Python 3 with `pip` is optional; the installer bootstraps it when absent.

### Linux / macOS

Install Qt 6.8.x development packages with Core, Gui, Qml, Quick, Quick Controls
2, and Quick Layouts, then run:

```bash
bash run.sh
```

[`scripts/run-unix.sh`](scripts/run-unix.sh) discovers `qmake`, exports Qt
plugin/QML/library paths, and runs Cargo. On Linux you can also let
[`requirements-install.sh`](requirements-install.sh) install a project-local
Qt 6.8.3 GCC kit into `target/qt/6.8.3/gcc_64`.

### Direct Cargo

If a Qt kit is already installed, point `QMAKE` at its `qmake` and ensure the
Qt `bin` directory is on `PATH` for the Qt DLLs:

```powershell
$env:QMAKE = "$PWD\target\qt\6.8.3\msvc2022_64\bin\qmake.exe"
$env:PATH = "$PWD\target\qt\6.8.3\msvc2022_64\bin;$env:PATH"
$env:QT_VERSION_MAJOR = "6"
cargo run --locked --bin rust_cxxqt_starter
```

```bash
export QMAKE=/path/to/Qt/6.8.3/gcc_64/bin/qmake
export QT_VERSION_MAJOR=6
export PATH="$(dirname "$QMAKE"):$PATH"
cargo run --locked --bin rust_cxxqt_starter
```

`build.rs` discovers `qmake` in this order: `QMAKE` (or gitignored
`.cargo/config.toml`), `QT_KIT`, project-local kits under `./.qt` and
`./target/qt`, then `qmake6`/`qmake` on `PATH`. Run
`bash scripts/configure-local-qt.sh` to generate a gitignored
`.cargo/config.toml` for a local kit, or inspect candidates with
`bash scripts/doctor-unix.sh` / `scripts/doctor-windows.ps1`.

## Project layout

| Path | Purpose |
| --- | --- |
| [`src/app/`](src/app/) | Qt-free domain logic: counter history, todo state, calendar validation, launcher search, settings schema |
| [`src/reactive/`](src/reactive/) | Qt-free signal-based reactivity runtime: `Runtime`, `Signal<T>`, `Computed<T>`, `Effect`, batching |
| [`src/bridge/`](src/bridge/) | cxx-qt `QObject` bridges plus the shared `SettingsStore` helper |
| [`src/utilities.rs`](src/utilities.rs) | `config_path`, atomic `JsonStore<T>`, `fuzzy_rank`, bounded `History<T>` |
| [`qml/`](qml/) | Qt Quick views, reusable components, example views, and the `AppTheme` dark palette singleton |
| [`src/lib.rs`](src/lib.rs) | Feature gates and `init_qt!()` |
| [`src/main.rs`](src/main.rs) | `QGuiApplication` / `QQmlApplicationEngine` bootstrap |
| [`examples/`](examples/) | Standalone Qt bootstrap binaries for the QML examples |
| [`build.rs`](build.rs) | `qmake` discovery, cxx-qt build, static QML module registration |
| [`scripts/`](scripts/) | Windows/Unix runners, diagnostics, local Qt configuration |
| [`TODOS.md`](TODOS.md) | Migration checklist and verification notes |

`Cargo.toml` enables the `qt` feature by default (`cxx`, `cxx-qt`,
`cxx-qt-lib` with `qt_gui`/`qt_qml`, and `cxx-qt-build` with
`link_qt_object_files`). Disable default features to build and test only the
Qt-free domain layer:

```bash
cargo test --no-default-features
```

## Bridge design contract

The contract for every module in `src/bridge/` is documented in
[`src/bridge/mod.rs`](src/bridge/mod.rs):

* Rust domain state in `src/app/` lives in a `reactive::Signal`; `Computed`
  nodes derive Qt-facing values and `Effect`s publish a snapshot + persist.
* Convert and validate at the Qt boundary (`QString`, model indices).
* Never panic across the FFI boundary; invalid input is a no-op or returns
  `false`.
* Emit Qt signals and model notifications only for real state changes.
* Keep `begin/endInsertRows`, `begin/endRemoveRows`, and `dataChanged` balanced.
* Persist through `SettingsStore`, which reloads and merges only the owning
  field so models need no shared global state.

### The bridges

| Model | Qt shape | State source | Highlights |
| --- | --- | --- | --- |
| `CounterModel` (`src/bridge/counter.rs`) | `QObject`, `#[qml_element]` | `Signal<app::counter::Counter>` | Computed `count`/`canUndo`/`canRedo`; invokables `increment`, `decrement`, `reset`, `undo`, `redo` run in `Runtime::batch`; only changed notify signals emitted |
| `TodoModel` (`src/bridge/todo.rs`) | `QAbstractListModel`, `#[qml_element]` | `Signal<app::todo::TodoList>` | Computed row `count`, view effect snapshot; `addTodo`/`removeTodo`/`setDone` return `bool`, diffed into balanced `begin/end` rows and `dataChanged` |
| `CalendarModel` (`src/bridge/calendar.rs`) | `QObject`, `#[qml_element]` | `Signal<app::calendar::Calendar>` | Computed ISO `selectedDate`; `setSelectedDate` trims at the boundary, validates ISO `YYYY-MM-DD`, rejects invalid/no-op dates |
| `LauncherModel` (`src/bridge/launcher.rs`) | `QObject`, `#[qml_element]` | `Signal<String>` + `Computed<Vec<Project>>` | Writable `query` (`setQuery`), read-only `results` (`QList<QVariant>` of `{id, title, description}`); query edits recompute fuzzy results in one batch |
| `ReactiveDemoModel` (`src/bridge/reactive_demo.rs`) | `QObject`, `#[qml_element]` | `reactive::Runtime` | Driven by `Signal`/`Computed`/`Effect`: `setFirst`, `setLast`, `batchUpdate`; exposes `fullName`, `status`, `effectRuns`, `computedRuns`, `graphEdges` |
| `ReactiveApiDemoModel` (`src/bridge/reactive_api_demo.rs`) | `QObject`, `#[qml_element]` | `reactive::Runtime` | Showcase for the extended API: `Runtime::writable`, `map`/`zip`, `watch`, `on_cleanup`, `untracked`/`peek`, `signal_with`, `pause`/`resume`, `transaction` (commit + panic rollback), `describe` with named nodes |

### QML theme

All views share [`qml/theme/AppTheme.qml`](qml/theme/AppTheme.qml), a
`pragma Singleton` dark palette (`window`, `surface`, `surfaceAlt`, `text`,
`textSecondary`, `accent`, `danger`, …). Every `ApplicationWindow` copies the
same values into its Basic-style `palette`, so Qt Quick Controls (buttons,
text fields, dialogs, list delegates) pick up identical tones; custom
surfaces read the colors directly from `AppTheme`.

### cxx-qt patterns used

* `#[cxx_qt::bridge]`, `extern "RustQt"`, `#[qobject]`, `#[qml_element]`, and a
  `type Model = super::ModelRust` alias to split generated Qt objects from
  plain Rust state.
* Controlled `#[qproperty(..., READ, NOTIFY = ...)]` with explicit
  `#[qsignal]` + `#[cxx_name]` for camelCase QML properties (`countChanged`,
  `canUndoChanged`, `resultsChanged`, `selectedDateChanged`).
* `#[qproperty(..., READ, WRITE = ..., NOTIFY = ...)]` for a custom setter
  (`setQuery` on `LauncherModel`).
* `#[qinvokable]` with `Pin<&mut Self>` / `&self`, `QString` parameters, and
  `bool` results where QML benefits from knowing whether a change occurred.
* `unsafe extern "C++"` + `include!("cxx-qt-lib/...")` for `QString`,
  `QVariant`, `QByteArray`, `QList`, `QHash`, `QVector`, and `QModelIndex`.
* `unsafe extern "C++Qt"` + `#[base = QAbstractListModel]`, `#[cxx_override]`
  for `data`/`roleNames`/`rowCount`, `#[qenum]` for model roles, and `#[inherit]`
  for inherited C++ signals/methods.
* `CxxQtType` (`rust()`, `rust_mut()`) to access the Rust state struct from
  `impl qobject::Model`.

Example: controlled property and signal in `CounterModel`:

```rust
#[qproperty(i64, count, READ, NOTIFY = count_changed)]
#[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = can_undo_changed)]
type CounterModel = super::CounterModelRust;

#[qsignal]
#[cxx_name = "countChanged"]
fn count_changed(self: Pin<&mut CounterModel>);
```

The reactive graph updates stored Rust fields and `sync()` emits only signals
whose values changed; QML binds to `counterModel.count` /
`counterModel.canUndo` and calls `counterModel.increment()` /
`counterModel.undo()` directly.

## Signal-based reactivity runtime

[`src/reactive/`](src/reactive/) is a dedicated, Qt-free SolidJS-style reactivity
runtime. Every launcher model (`counter`, `todo`, `calendar`, `launcher`) is
driven by it: domain rules from `src/app/` run inside `Signal<Domain>`,
`Computed` nodes derive Qt-facing values, and `Effect`s publish a view snapshot
and persist real changes.

The runtime is a single-threaded arena of nodes owned by the Qt GUI thread. It
uses `Rc<RefCell<...>>`, so `Runtime`, `Signal<T>`, `Computed<T>`, and `Effect`
are `!Send` / `!Sync` by construction — no lock is ever held across the cxx-qt
FFI boundary.

#### Core API

| API | Behavior |
| --- | --- |
| `Runtime::signal(value)` -> `Signal<T>` | Writable value; `get()`, `peek()`, `set(value) -> bool`, `update(\|v\| ...) -> bool`, `map(f)`. Equal writes are ignored. |
| `Runtime::signal_with(value, eq)` | Signal with a custom equality predicate (e.g. `f64` epsilon). |
| `Runtime::computed(\|rt\| ...)` -> `Computed<T>` | Memoized derivation; first evaluated on read, invalidated when tracked dependencies change, recomputed eagerly during propagation, and equality-guarded with `PartialEq`. Supports `get()`, `peek()`, `map(f)`. |
| `Runtime::computed_with(\|rt\| ..., eq)` | Computed with a custom equality predicate (no `PartialEq` bound on `T`). |
| `Runtime::effect(\|rt\| ...)` -> `Effect` | Runs immediately to discover dependencies, then reruns once per batch when dependencies change; `dispose()`, `pause()`, `resume()`, `is_active()`, `is_paused()`. |
| `Runtime::watch(derive, on_change)` -> `Effect` | Skips the initial run and calls `on_change(&old, &new)` on every real change of the derived value. |
| `Runtime::writable(get, set)` -> `WritableComputed<T>` | Two-way derived value; `get`/`peek` read from a computed, `set`/`update` run the setter inside a batch and return whether the derived value changed. |
| `Runtime::batch(\|\| ...)` | Coalesces nested writes into a single recomputation/effect pass. Panicking discards pending work and leaves the runtime usable. |
| `Runtime::zip(&a, &b, f)` | Convenience computed combining two signals. |

#### Lifecycle, control, and diagnostics

| API | Behavior |
| --- | --- |
| `Runtime::on_cleanup(f)` | Registers a cleanup for the active effect or computed; runs before each rerun and on `Effect::dispose()`. Panics outside a reactive observer. |
| `Runtime::untracked(\|\| ...)` | Temporarily disables dependency tracking; restores the observer stack even on panic. |
| `Runtime::flush()` | Explicitly drains pending recomputes/effects (idempotent). |
| `Runtime::transaction(\|\| ...)` -> `std::thread::Result<R>` | Atomic batch: commits effects on success; on panic rolls back signal values and nodes created inside, marks computeds dirty, discards cleanups/pending work, and leaves the runtime usable. |
| `Runtime::stats()` / `Runtime::describe()` | Aggregate counts (`RuntimeStats`) or node-by-node `NodeInfo` (kind, name, dependencies, dependents, dirty/active/paused). |
| `Signal::named` / `Computed::named` / `Effect::named` | Chainable diagnostic names surfaced by `describe()`. |

Reading a signal or computed inside a computed/effect records a dependency
automatically, and dependencies are rebuilt on every recomputation (branching
is supported). Writes made by an effect (including `Signal::update`) are
untracked, so an effect cannot accidentally subscribe to its own output.
Self-referential computeds and runaway effect -> signal -> effect cycles are
detected with a panic rather than an infinite loop.

Example:

```rust
use rust_cxxqt_starter::reactive::Runtime;

let rt = Runtime::new();
let first = rt.signal("Ada".to_owned());
let last = rt.signal("Lovelace".to_owned());
let full = rt.computed({
    let (first, last) = (first.clone(), last.clone());
    move |_| format!("{} {}", first.get(), last.get()).trim().to_owned()
});
let observed = rt.signal(String::new());
let _effect = rt.effect({
    let (full, observed) = (full.clone(), observed.clone());
    move |_| { observed.set(full.get()); }
});

assert_eq!(observed.get(), "Ada Lovelace");
rt.batch(|| {
    first.set("Grace".to_owned());
    last.set("Hopper".to_owned());
});
assert_eq!(observed.get(), "Grace Hopper");

let _watch = rt.watch(
    move |_| full.get(),
    move |old, new| println!("{old} -> {new}"),
);
```

### Qt integration pattern

[`src/bridge/reactive_adapter.rs`](src/bridge/reactive_adapter.rs) provides the
shared `ReactiveView<S>` projection used by all four launcher bridges:

```text
QML invokable -> Runtime::batch -> Signal<Domain>
                                      │
                 Computed (Qt-facing values)
                                      │
              Effect -> Signal<View> ─┴─> Effect -> SettingsStore
                                      │
               QObject::sync(): diff View vs cached Qt fields
                                      │
                 emit only real property / model notifications
```

Effects never capture `Pin<&mut QObject>`, so no self-referential pointer or
borrow crosses the cxx-qt FFI boundary. Persistence uses a dedicated effect
that is implemented with `Runtime::watch` (so it registers its dependency on
the initial run but skips saving the state loaded from `settings.json`). Each `sync()` compares the published
snapshot against cached Qt fields and emits only real transitions;
`TodoModel::sync()` diffs row sequences into `begin/endRemoveRows`,
`begin/endInsertRows`, and `dataChanged`.

[`src/bridge/reactive_demo.rs`](src/bridge/reactive_demo.rs) is the smaller
standalone demo (`examples/reactive.rs`): `batchUpdate` coalesces two signal
writes into one effect run and exposes `effectRuns` / `computedRuns` /
`graphEdges` for inspection in QML.

[`src/bridge/reactive_api_demo.rs`](src/bridge/reactive_api_demo.rs) is the
extended-API showcase (`examples/reactive_api.rs`, loaded by
`qml/examples/ReactiveApiExample.qml`): one panel per API — writable computed,
`map`/`zip` derivations, `watch` transitions, `on_cleanup` ordering,
untracked/`peek` run counters, epsilon equality, pausable effects,
commit/rollback transactions, and the live `describe()` graph.

Runtime internals and semantics are covered by 27 unit tests plus 2 doctests in
`src/reactive/`; the adapter pipeline has an additional unit test in
`src/bridge/reactive_adapter.rs` (43 unit tests total with `--features qt`).

## Demo workspace

Type in the launcher search field to fuzzy-rank projects by title and
description (titles rank first; descriptions are only fuzzied when no title
matches, so short queries stay precise). Open the selected project with the
button or Enter, and return to the launcher with **Back to launcher** or Escape.

| Project | Controls |
| --- | --- |
| Counter | Increment, decrement, reset, undo, redo; button states follow `canUndo`/`canRedo` |
| Todo | Add tasks, check them off, delete the selected task; draft clears only on successful add |
| Monthly Calendar | Browse months and select a date; invalid dates are ignored |
| Signal Reactivity | Set names individually or with `Runtime::batch`; effect and computed run counters |
| Reactive API Showcase | One panel per extended API: writable, `map`/`zip`, `watch`, `on_cleanup`, untracked reads, epsilon writes, pause/resume, transactions, live `describe()` |

The registry in [`src/app/launcher.rs`](src/app/launcher.rs) is the single
source of truth for launcher entries. The test
`every_project_is_routed_and_hosted_by_main_qml` enforces the contract that
every `Project` has a page file in `qml/pages/` and that `qml/Main.qml` both
routes its id in `openProject()` and maps it in `pageIndex()`, so a new demo
cannot be added without being reachable from the launcher GUI.

Counter values, todo items, and the selected date are saved to `settings.json`
in the platform configuration directory derived from `settings_path()`. Undo
and redo history is session-only. If settings are missing, defaults are used;
if unreadable or invalid JSON, defaults are used with a warning and the existing
file is left untouched.

The project was renamed; the settings path changed with it and old settings
files are not auto-migrated.

## Examples

```powershell
cargo run --example counter
cargo run --example components
cargo run --example reactive
cargo run --example reactive_api
```

All four examples load QML from the same compiled `com.rustcxxqt.starter`
module:

* `examples/counter.rs` loads `qml/examples/CounterExample.qml` (`CounterModel`).
* `examples/components.rs` loads `qml/examples/ComponentsExample.qml`
  (accordion with exclusive/non-exclusive modes, modal confirm dialog, and a
  three-step contact wizard with name/email validation).
* `examples/reactive.rs` loads `qml/examples/ReactiveExample.qml`
  (`ReactiveDemoModel`): edit the two names and compare `effectRuns` and
  `computedRuns` for individual updates versus **Batch update**.
* `examples/reactive_api.rs` loads `qml/examples/ReactiveApiExample.qml`
  (`ReactiveApiDemoModel`): one interactive panel per extended reactivity API,
  from `Runtime::writable` through `Runtime::transaction` and `describe()`.

The reactive example windows are thin `ApplicationWindow` shells around the
shared pages `qml/pages/Reactive.qml` and `qml/pages/ReactiveApi.qml`, which
are the same components the main window hosts from its launcher.

## Development checks

On Windows, run Qt-enabled checks through the runner so Qt DLLs are on `PATH`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/run-windows.ps1 -CargoArgs "test --all-targets --locked"
powershell -ExecutionPolicy Bypass -File scripts/run-windows.ps1 -CargoArgs "clippy --all-targets -- -D warnings"
cargo fmt --all -- --check
cargo test --no-default-features
cargo doc --no-deps
```

On Unix, export `QMAKE` and Qt's `bin` on `PATH`, or use the runner:

```bash
bash scripts/run-unix.sh test --all-targets
cargo fmt --all -- --check
cargo test --no-default-features
```

For a headless smoke run on Linux:

```bash
export QT_QPA_PLATFORM=offscreen
export QT_QUICK_BACKEND=software
bash scripts/run-unix.sh
```

Set `RUST_LOG=info` to change log verbosity (default: `warn`).

### Adding a new bridge experiment

1. Put pure Rust state and rules in `src/app/` so they stay testable with
   `--no-default-features`; derive `Clone + PartialEq` so the state can live in
   a `reactive::Signal`.
2. Add `src/bridge/<name>.rs` with `#[cxx_qt::bridge]`, a
   `#[qobject]`/`#[qml_element]` type alias, a `Runtime` + `Signal<Domain>` +
   `Computed` + `ReactiveView` graph, and `impl qobject::<Name>` whose
   invokables write signals inside `Runtime::batch` and call `sync()`.
3. Export the generated type in `src/bridge/mod.rs` and add the file to
   `.files([...])` in `build.rs`.
4. Add a `.qml` view in `qml/` and list it in `.qml_files([...])` in `build.rs`.
5. Instantiate the QML type in `qml/Main.qml` or an example view.
6. Run `cargo fmt --all -- --check`, `cargo test --all-targets`, and
   `cargo clippy --all-targets -- -D warnings` with Qt available.

### Renaming the project identifiers

When changing the crate or QML module URI, update these together:

* `Cargo.toml`: `[package] name`, `default-run`, `[[bin]] name`.
* `src/lib.rs`: `cxx_qt_init_crate_*` and `cxx_qt_init_qml_module_*` symbols in
  `init_qt!()` (they must match the crate name and QML module URI).
* `build.rs`: `QmlModule::new(...)`.
* `qml/`: every `import ... 1.0`.
* `src/main.rs` and `examples/*.rs`: `use <crate> as _;`, `<crate>::init_qt!();`,
  and `qrc:/qt/qml/<uri-as-path>/...` URLs.
* `run.sh`, `scripts/run-unix.sh`, `scripts/run-windows.ps1`: default `--bin`
  command.
* `src/app/settings.rs`: `settings_path()` (changing it moves the config file).

## Environment variables

| Variable | Purpose |
| --- | --- |
| `QMAKE` | Full path to `qmake` (highest priority; watched by `build.rs`) |
| `QT_KIT` | Qt kit directory used by the root launchers and `build.rs` |
| `QT_VERSION_MAJOR` | Force Qt major version (e.g. `6`) for cxx-qt / qt-build-utils |
| `QT_PLUGIN_PATH`, `QML_IMPORT_PATH`, `QML2_IMPORT_PATH` | Qt runtime plugin/QML import directories |
| `QT_QPA_PLATFORM`, `QT_QUICK_BACKEND` | Qt platform plugin and QML renderer (`offscreen`, `software`, …) |
| `PYTHON` | Optional Python executable used by `requirements-install.bat` |

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| `Qt/qmake was not found` | Run `requirements-install.bat` / `requirements-install.sh`, place a kit under `./.qt` or `target/qt`, add `qmake` to `PATH`, or set `QMAKE`. Inspect candidates with `scripts/doctor-windows.ps1` or `bash scripts/doctor-unix.sh`. |
| `api-ms-win-crt-*.dll` missing / `0xC0000135` | Launch via `.\run.bat` / `scripts/run-windows.ps1` (adds `System32\downlevel` to `PATH`) or ensure the Qt kit's `bin` directory is on `PATH`. |
| `link.exe` / `cl.exe` not found | Install VS 2022 Build Tools with *Desktop development with C++* and use `.\run.bat` to load `vcvars64.bat`. |
| Python not found during Qt install | `requirements-install.bat` bootstraps Python + `aqtinstall` under `target/qt-tools/`; set `PYTHON` for a specific interpreter. |
| `failed to remove file ... rust_cxxqt_starter.exe (os error 5)` | Close the running app window before rebuilding. |
| `QML module com.rustcxxqt.starter not found` | Verify every bridge file is in `build.rs` `.files([...])` and every QML file in `.qml_files([...])`; check `QT_PLUGIN_PATH` / `QML_IMPORT_PATH`. |

## Release distribution

Build the release executable and deploy the matching Qt runtime with the kit's
`windeployqt`. Point `--qmldir` at `qml/` so Qt Quick Controls and Layouts QML
modules are detected. The app's own QML module is compiled into the executable
as static resources/plugins.

```powershell
cargo build --release --locked
& "$env:QT_KIT\bin\windeployqt.exe" --release --qmldir qml target\release\rust_cxxqt_starter.exe
```

Verify the deployed directory includes the Qt Quick Controls and Layouts QML
modules before distributing. Qt Quick Controls 2 is available under LGPLv3,
GPLv3, or a commercial Qt license; review the
[Qt licensing terms](https://www.qt.io/licensing/) before distribution.
