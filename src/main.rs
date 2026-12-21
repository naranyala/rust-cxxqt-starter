mod launcher;
mod settings;

use launcher::Project;
use monograph_rust_qt::{
    qt::{self, LabelRole, ListMode},
    utilities::History,
};
use std::{cell::RefCell, path::PathBuf};

#[derive(Clone, Copy)]
struct Ui {
    window: qt::Window,
    home: qt::Container,
    counter: qt::Container,
    todo: qt::Container,
    calendar: qt::Container,
    search: qt::Input,
    projects: qt::List,
    results: qt::Label,
    count: qt::Label,
    undo: qt::Button,
    redo: qt::Button,
    draft: qt::Input,
    tasks: qt::List,
    date: qt::Label,
}

struct AppState {
    settings: settings::Settings,
    settings_path: Option<PathBuf>,
    history: History<u64>,
    ui: Option<Ui>,
    projects: Vec<Project>,
    draft: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: settings::Settings::default(),
            settings_path: None,
            history: History::new(0, 100),
            ui: None,
            projects: Vec::new(),
            draft: String::new(),
        }
    }
}

thread_local! {
    static STATE: RefCell<AppState> = RefCell::new(AppState::default());
}

fn initialize_settings() {
    match settings::settings_path().and_then(|path| {
        let settings = settings::load(&path)?;
        let history = History::new(settings.count, 100);
        Ok(AppState {
            settings,
            history,
            settings_path: Some(path),
            ..AppState::default()
        })
    }) {
        Ok(state) => STATE.with(|current| *current.borrow_mut() = state),
        Err(error) => log::warn!("Settings unavailable; changes will not be saved: {error:#}"),
    }
}

fn save_settings() {
    STATE.with(|current| {
        let state = current.borrow();
        if let Some(path) = &state.settings_path
            && let Err(error) = settings::save(path, &state.settings)
        {
            log::warn!("Could not save settings: {error:#}");
        }
    });
}

fn ui() -> Ui {
    STATE.with(|current| current.borrow().ui.expect("Window has been initialized"))
}

fn refresh_projects(query: &str) {
    let projects = launcher::search(query);
    let labels: Vec<_> = projects
        .iter()
        .map(|project| format!("{}  ·  {}", project.title(), project.description()))
        .collect();
    STATE.with(|current| current.borrow_mut().projects = projects);
    let ui = ui();
    ui.projects.clear();
    for label in &labels {
        ui.projects.add(label, false);
    }
    ui.projects.select_first();
    ui.results.set_text(&format!("{} projects", labels.len()));
}

fn refresh_count() {
    let (count, undo, redo) = STATE.with(|current| {
        let state = current.borrow();
        (
            state.settings.count,
            state.history.can_undo(),
            state.history.can_redo(),
        )
    });
    let ui = ui();
    ui.count.set_text(&count.to_string());
    ui.undo.set_enabled(undo);
    ui.redo.set_enabled(redo);
}

fn change_count(change: impl FnOnce(&mut History<u64>)) {
    STATE.with(|current| {
        let mut state = current.borrow_mut();
        change(&mut state.history);
        state.settings.count = *state.history.current();
    });
    refresh_count();
    save_settings();
}

fn refresh_tasks() {
    let tasks = STATE.with(|current| {
        current
            .borrow()
            .settings
            .todos
            .iter()
            .map(|task| (task.text.clone(), task.done))
            .collect::<Vec<_>>()
    });
    let list = ui().tasks;
    list.clear();
    for (text, done) in tasks {
        list.add(&text, done);
    }
}

fn open_project(row: usize) {
    let project = STATE.with(|current| current.borrow().projects.get(row).copied());
    let ui = ui();
    if let Some(project) = project {
        ui.window.show(match project {
            Project::Counter => ui.counter,
            Project::Todo => ui.todo,
            Project::Calendar => ui.calendar,
        });
    }
}

fn open_selected() {
    if let Some(row) = ui().projects.selected() {
        open_project(row);
    }
}

fn back() {
    let ui = ui();
    ui.window.show(ui.home);
    ui.search.focus();
}

fn add_task() {
    let added = STATE.with(|current| {
        let mut state = current.borrow_mut();
        let text = state.draft.trim().to_owned();
        if text.is_empty() {
            return false;
        }
        state
            .settings
            .todos
            .push(settings::Todo { text, done: false });
        state.draft.clear();
        true
    });
    if added {
        ui().draft.clear();
        ui().draft.focus();
        refresh_tasks();
        save_settings();
    }
}

fn delete_task() {
    let Some(row) = ui().tasks.selected() else {
        return;
    };
    let deleted = STATE.with(|current| {
        let mut state = current.borrow_mut();
        if row >= state.settings.todos.len() {
            return false;
        }
        state.settings.todos.remove(row);
        true
    });
    if deleted {
        refresh_tasks();
        save_settings();
    }
}

fn project_page(window: qt::Window, title: &str, description: &str) -> qt::Container {
    let page = window.page();
    page.button("← Back to launcher", back);
    page.label(title, LabelRole::Heading);
    page.label(description, LabelRole::Muted);
    page.on_escape(back);
    page
}

fn build_window(window: qt::Window) {
    let home = window.page();
    home.label("Project launcher", LabelRole::Heading);
    home.label("Search and open a project.", LabelRole::Muted);
    let search = home.input(
        "Fuzzy search projects…",
        |text| refresh_projects(&text),
        open_selected,
    );
    let results = home.label("3 projects", LabelRole::Muted);
    let projects = home.list(ListMode::Plain, |event| open_project(event.row));
    home.button("Open selected project", open_selected);

    let counter = project_page(
        window,
        "Counter",
        "Track a number. Changes are saved automatically.",
    );
    let count = counter.label("0", LabelRole::Value);
    let controls = counter.row();
    controls.button("Increment", || {
        change_count(|history| history.record(history.current().saturating_add(1)))
    });
    controls.button("Decrement", || {
        change_count(|history| history.record(history.current().saturating_sub(1)))
    });
    controls.button("Reset to zero", || {
        change_count(|history| history.record(0))
    });
    let history_controls = counter.row();
    let undo = history_controls.button("Undo", || {
        change_count(|history| {
            history.undo();
        })
    });
    let redo = history_controls.button("Redo", || {
        change_count(|history| {
            history.redo();
        })
    });
    counter.stretch();

    let todo = project_page(
        window,
        "Todo",
        "Add tasks and check them off as you finish.",
    );
    let draft = todo.input(
        "Enter a new task…",
        |text| STATE.with(|current| current.borrow_mut().draft = text),
        add_task,
    );
    todo.button("Add task", add_task);
    let tasks = todo.list(ListMode::Checkable, |event| {
        let changed = STATE.with(|current| {
            let mut state = current.borrow_mut();
            if let (Some(task), Some(done)) =
                (state.settings.todos.get_mut(event.row), event.checked)
            {
                task.done = done;
                true
            } else {
                false
            }
        });
        if changed {
            save_settings();
        }
    });
    todo.button("Delete selected task", delete_task);

    let calendar = project_page(
        window,
        "Monthly Calendar",
        "Browse months and select a day.",
    );
    let date = calendar.label("Selected date", LabelRole::Value);
    let selected = STATE.with(|current| {
        current
            .borrow()
            .settings
            .selected_date
            .clone()
            .unwrap_or_default()
    });
    let calendar_widget = calendar.calendar(&selected, |text| {
        let label = format!("Selected date: {text}");
        let changed = STATE.with(|current| {
            let mut state = current.borrow_mut();
            if state.settings.selected_date.as_ref() == Some(&text) {
                return false;
            }
            state.settings.selected_date = Some(text);
            true
        });
        ui().date.set_text(&label);
        if changed {
            save_settings();
        }
    });

    STATE.with(|current| {
        current.borrow_mut().ui = Some(Ui {
            window,
            home,
            counter,
            todo,
            calendar,
            search,
            projects,
            results,
            count,
            undo,
            redo,
            draft,
            tasks,
            date,
        })
    });
    refresh_projects("");
    refresh_count();
    refresh_tasks();
    calendar_widget.notify();
    window.show(home);
    search.focus();
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    initialize_settings();
    let exit_code = qt::run("Monograph Workspace", 720, 540, build_window);
    std::process::exit(exit_code);
}
