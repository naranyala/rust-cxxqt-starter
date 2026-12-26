# TODOs: migrate to cxx-qt + QML (Option B)

Chosen direction: **Option B — QML/Qt Quick views over Rust `QObject` models
implemented with cxx-qt**. No C++ Widgets layer remains.

Target stack:

- `cxx-qt`, `cxx-qt-lib`, `cxx-qt-build` pinned to `0.10.x` (latest `0.10.0`,
  MSRV 1.85; compatible with this repo's Rust/edition 2024).
- Rust owns all application state and behaviour as `#[cxx_qt::bridge]`
  `QObject`s exposed to QML with `#[qml_element]`/`#[qml_singleton]`.
- QML/Qt Quick owns all layout, styling, navigation, dialogs, and validation.
- Build is Cargo-only via `CxxQtBuilder::new_qml_module(...)`; `qmake`/`QMAKE`
  locates Qt.
- `src/app/` stays Qt-free and testable with `--no-default-features`.

Verification note: on 2026-12-22 the Cargo-only build, native tests, clippy,
docs, headless main/example smoke tests, and settings persistence/invalid-JSON
checks passed on Linux with Qt 6.8.3 (GCC). On 2026-12-24 `./run.sh` was also
verified to launch the visible `Rust cxx-qt Starter` X11 window on a Wayland
session via xcb (XWayland). Items that explicitly depend on the Windows MSVC
kit or a release deployment are still pending and remain unchecked.

Local follow-up (2026-12-22, Windows, no Qt kit installed): resolved merge
conflicts in favor of the cxx-qt/QML migration and removed leftover legacy
Widgets/C++ bridge artifacts. Verified `cargo fmt --check`,
`cargo test --no-default-features --lib`, `cargo clippy --no-default-features --lib -- -D warnings`,
and `cargo doc --no-deps --no-default-features`. Qt-enabled build/tests/release
and GUI parity remain blocked here because `qmake`/Qt 6.8.3 MSVC kit is not installed.

---

## Phase 0 — Spike and prerequisites

- [ ] Create a spike branch and verify Qt 6.8.3 MSVC x64 kit provides
  `qmake.exe`, `qmlcachegen.exe`, `qmllint.exe`, and the required Qt modules
  (`Core`, `Gui`, `Qml`, `Quick`, `QuickControls2` if used).
- [ ] Confirm `QMAKE` discovery works from the project-local kit
  (`target/qt/6.8.3/msvc2022_64/bin/qmake.exe`) and from `QT_KIT`.
- [ ] Add a minimal `#[cxx_qt::bridge]` `QObject` + `QmlModule` + QML window and
  prove `cargo run` works on Windows MSVC **without CMake**.
- [x] Verify `QGuiApplication` + `QQmlApplicationEngine` startup from Rust
  (`cxx-qt-lib::QGuiApplication`, `QQmlApplicationEngine`, `QUrl`).
- [x] Verify `cargo build --no-default-features` and
  `cargo test --no-default-features --lib` stay Qt-free.
- [x] Decide model instantiation/registration for QML (each model is a
  `#[qml_element]` instantiated in `Main.qml`; settings are loaded once in each
  model's `SettingsStore::load()` before QML binds). Record the decision near
  the bridge code.
- [x] Decide whether Windows-only guards in `build.rs`/scripts are dropped now
  or after Windows parity is signed off. (cxx-qt itself supports Linux/macOS;
  `build.rs` is cross-platform and the `.sh` scripts now run natively on
  Linux/macOS while delegating to the batch scripts on Windows.)

## Phase 1 — Build system switch

- [x] Update `Cargo.toml`:
  - [x] `default = ["qt"]`; make `qt` enable optional `cxx`, `cxx-qt`,
    `cxx-qt-lib` (`qt_gui`, `qt_qml`, `qt_quickcontrols` or `qt_full`), and
    optional `cxx-qt-build` build-dependency.
  - [x] Remove CMake-only assumptions; keep existing app deps
    (`anyhow`, `directories`, `env_logger`, `fuzzy-matcher`, `log`, `serde`,
    `serde_json`, `tempfile`).
  - [x] Regenerate `Cargo.lock` and keep `--locked` in run/release flows.
- [x] Rewrite `build.rs` around
  `CxxQtBuilder::new_qml_module(QmlModule::new("com.rustcxxqt.starter").qml_files(...))`
  with `.files([...])` listing every file containing `#[cxx_qt::bridge]`,
  `.qt_module("Quick")` / `"QuickControls2"` as needed, and early return when
  `CARGO_FEATURE_QT` is absent.
- [x] Gate bridge modules with `#[cfg(feature = "qt")]`; keep `utilities` and
  domain modules available without Qt.
- [x] Delete `native/CMakeLists.txt` when no CMake usages remain.
- [x] Update `run.bat`/`requirements-install.bat` (and `.sh` wrappers) to export
  `QMAKE` (and `QT_VERSION_MAJOR=6` if needed) instead of requiring CMake on
  `PATH`.
- [x] Update README prerequisites: remove CMake, document `qmake`/Qt QML
  modules and dev environment expectations.

## Phase 2 — Extract Qt-free domain logic (`src/app/`)

- [x] `src/app/counter.rs`: `History<u64>` wrapper/invariants (limit 100),
  increment (saturating add), decrement (saturating sub), reset, undo/redo,
  `can_undo`/`can_redo`.
- [x] `src/app/todo.rs`: task add/trim/non-empty check, toggle done, delete by
  row index, bounds checks.
- [x] `src/app/calendar.rs`: selected ISO date validation/state transitions;
  ignore no-op selections.
- [x] `src/app/launcher.rs`: move `Project`, title/description, fuzzy search
  over titles then descriptions (preserve current ordering/dedupe).
- [x] `src/app/settings.rs`: keep `Settings`/`Todo` serde schema and
  `settings.json` path (`com`/`RustCxxQtStarter`/`Rust cxx-qt Starter`) (renamed with the project; previous project-name path is not auto-migrated).
- [x] Remove global `thread_local! STATE`/`Ui` architecture from `main.rs`.
- [x] Add/extend unit tests for counter, todo, calendar, launcher, settings;
  ensure they run with `cargo test --no-default-features --lib`.

## Phase 3 — Rust QObject bridges (`src/bridge/`)

- [x] `CounterModel` (`QObject`):
  - [x] Properties: `count` (`i64`, converted from `u64`), read-only
    `canUndo`/`canRedo`.
  - [x] Invokables: `increment`, `decrement`, `reset`, `undo`, `redo`.
  - [x] Emit property notifications; persist count on each change; preserve
    in-session history limit.
- [x] `TodoModel` (`QObject`):
  - [x] `#[base = QAbstractListModel]` with `rowCount`, `data`, roles for
    text/done, and `setDone` invoked from QML for check handling.
  - [x] Invokables: `addTodo(QString)`, `removeTodo(i32)`; persist on
    add/toggle/delete.
  - [x] Confirm behavior matches current Todo page (trim, ignore blank, clear
    draft after add).
- [x] `CalendarModel` (`QObject`):
  - [x] Property `selectedDate` (ISO `QString`), invokable setter rejecting
    invalid dates, save only on real change.
- [x] `LauncherModel` (`QObject`):
  - [x] Property `query`; result entries (list/model) with title/description
    and stable project identifier.
  - [x] QML-owned page state/navigation: the selected result is opened from the
    QML view, including Enter/double-click; no Rust-side global handle table.
- [x] Bridge hygiene:
  - [x] Use `QString` at the Qt boundary; convert to/from Rust types with
    checked handling.
  - [x] Avoid panics inside invokables/setters (no `unwrap`/`expect` across
    C++/Rust boundary); validate indices/input.
  - [x] Keep model state owned inside Rust structs; no global handle tables.
  - [x] Confirm all bridge files are listed in `CxxQtBuilder::files`.

## Phase 4 — QML UI (`qml/`)

- [x] `Main.qml`: window title "Rust cxx-qt Starter", 720x540 default,
  page/stack navigation (launcher, counter, todo, calendar), back action.
- [x] `Launcher.qml`: search field (fuzzy filter as you type), result list
  with title/description, count label, "Open selected project" button,
  Enter-to-open, Escape-to-back, initial focus on search.
- [x] `Counter.qml`: count display, Increment/Decrement/Reset/Undo/Redo,
  disabled states from `canUndo`/`canRedo`, Back button.
- [x] `Todo.qml`: draft input with Add on Enter/button, checkable task list,
  Delete selected task, Back button.
- [x] `Calendar.qml`: monthly calendar, selected-date label, Back button,
  selection sync with `CalendarModel` without feedback loops.
- [x] Recreate current visual design in QML (light palette, heading/value/muted
  text roles, button/input/list/calendar styling, Segoe UI fallback).
- [x] Recreate keyboard behavior (Escape returns to launcher, Enter submits).
- [x] `components/Accordion.qml`: exclusive and non-exclusive modes.
- [x] `components/ConfirmDialog.qml`: modal note/confirm dialog returning
  accept/cancel.
- [x] `components/ContactWizard.qml`: three steps with name and basic email
  validation before advancing/finishing.
- [x] Register all models/QML files in the `QmlModule`; verify QML type
  generation and headless runtime loading (Qt 6.8.3 `qmlcachegen` + app smoke
  tests produced no QML errors).
- [x] Replace the light palette with a blend-matched dark theme: shared
  `qml/theme/AppTheme.qml` singleton, `palette` mirroring in every
  `ApplicationWindow`, and restyled pages, components, and example views.
- [x] Add `qml/examples/ReactiveApiExample.qml` (with `examples/reactive_api.rs`)
  as an interactive showcase: one panel per extended reactivity API.

## Phase 5 — Remove legacy Qt Widgets bridge and examples

- [x] Delete `src/qt.rs`, `src/qt/ffi.rs`, and the old `src/qt/` module.
- [x] Delete `native/qt_bridge.cpp` and any remaining CMake/native files.
- [x] Remove `QWidget` handle types, callback registries, and callback panic
  wrapper code that only served the C bridge.
- [x] Rewrite `examples/counter.rs` using `CounterModel` + QML view.
- [x] Rewrite `examples/components.rs` as the QML accordion/dialog/wizard demo
  (with Rust-side validation if kept in Rust).
- [x] Decide how example QML resources are built/registered (QML module
  resources) and verify `cargo run --example counter` and
  `cargo run --example components`.

## Phase 6 — Documentation, packaging, and verification

- [x] Update `README.md`: architecture, Rust/QML layout, cxx-qt build with
  `QMAKE`, no-CMake prerequisites, examples, development checks, release
  deployment (`windeployqt` + QML import/QML module deployment), licensing
  note for Qt Quick Controls.
- [x] Replace old "Qt API examples" (typed widget handles) with cxx-qt/QObject
  patterns and current model/QML examples.
- [x] Update project layout table (new `src/app/`, `src/bridge/`, `qml/`;
  removed `native/` and `src/qt*`).
- [ ] Verify release build and deployment on Windows with the 6.8.3 kit,
  including QML runtime/import discovery.
- [ ] Run checks:
  - [x] `cargo fmt --check`
  - [x] `cargo test --all-targets`
  - [x] `cargo test --no-default-features --lib`
  - [x] `cargo clippy --all-targets -- -D warnings`
  - [x] `cargo doc --no-deps`
  - [ ] `cargo build --release --locked`
- [ ] Manual parity checklist:
  - [ ] Launcher fuzzy search/ranking, empty query lists all 5 projects,
    Enter/open/back/Escape work.
  - [ ] Counter increment/decrement/reset/undo/redo, button enable states.
  - [ ] Todo add/trim/ignore-blank, toggle, delete selected, persistence.
  - [ ] Calendar month browsing, date selection, persistence, restart reload.
  - [x] Settings file remains compatible with existing `settings.json`;
    invalid JSON falls back to defaults without overwriting.
  - [ ] Examples: accordion exclusivity, modal dialog accept/cancel, wizard
    validation prevents invalid name/email progression.
- [x] Add Linux/macOS native build/run support and remove Windows-only script
  guards (verified on Linux Wayland/XWayland with Qt 6.8.3 GCC).

## Phase 7 — Dedicated signal-based reactivity runtime

- [x] Implement Qt-free, GUI-thread-local reactive graph in `src/reactive/`
      (`Runtime`, `Signal<T>`, `Computed<T>`, `Effect`, `RuntimeStats`).
- [x] Automatic dependency tracking with dynamic dependencies, equality guards,
      nested `Runtime::batch`, effect disposal, cycle detection, and panic-safe
      batch/flush cleanup.
- [x] Add 15 unit tests + doctest; `cargo test --no-default-features` stays
      Qt-free and green.
- [x] Add `ReactiveDemoModel` bridge (`src/bridge/reactive_demo.rs`) and
      `examples/reactive.rs` + `qml/examples/ReactiveExample.qml` demo.
- [x] Verify Qt-enabled check/clippy/test/build and offscreen smoke runs
      with Qt 6.8.3 GCC.
- [x] Migrate all four launcher bridges (`counter`, `todo`, `calendar`,
      `launcher`) to `Signal<Domain>` / `Computed` / `Effect` via the shared
      `ReactiveView` adapter (`src/bridge/reactive_adapter.rs`), preserving the
      QML property/invokable contract, balanced list-model notifications, and
      `SettingsStore` persistence.
- [x] Add adapter unit test verifying initial-load skip, derived snapshots,
      equality guards, and batch coalescing.
- [x] Enrich runtime API: `peek`/`untracked`, `watch`, `on_cleanup`, custom
      equality (`signal_with`/`computed_with`), `map`/`zip`, `writable`,
      explicit `flush`, `transaction` rollback, `pause`/`resume`, named nodes
      and `describe()`.
- [x] Cover every new API with unit tests (27 runtime tests + 1 adapter test +
      2 doctests; 43 Qt-enabled unit tests total).
- [x] Add `ReactiveApiDemoModel` showcase bridge
      (`src/bridge/reactive_api_demo.rs`) with `WritableComputed::named` and a
      `sync()` that diffs a 14-field snapshot, so every panel demos one API:
      `writable`, `map`/`zip`, `watch`, `on_cleanup`, `untracked`/`peek`,
      `signal_with`, `pause`/`resume`, `transaction` commit + rollback, and
      `describe()`.
- [x] List the reactive demos in the launcher GUI: `Project::Reactive` and
      `Project::ReactiveApi` entries, shared pages `qml/pages/Reactive.qml` /
      `qml/pages/ReactiveApi.qml` hosted by `Main.qml` (the example binaries
      are now thin windows around them), plus title-first fuzzy ranking so
      short queries stay precise.
- [x] Dedicated launcher validation added first and kept green:
      `every_project_is_routed_and_hosted_by_main_qml` requires every `Project`
      to have a page file and `Main.qml` to route and host it, and
      `demo_projects_are_searchable` covers the new entries.

## Definition of done

- [x] No hand-written C FFI, handle registry, or Widgets C++ bridge remains.
- [x] Every UI behaviour is backed by a Rust cxx-qt model/QObject and a QML view.
- [ ] All checks above pass on Windows MSVC and `--no-default-features` remains
  Qt-free and cross-platform.
