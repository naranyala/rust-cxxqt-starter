mod launcher;
mod settings;

use monograph_rust_qt::{
    qt::{self, LabelRole, ListMode},
    utilities::History,
};
use std::{cell::RefCell, collections::HashMap, path::PathBuf};

#[derive(Clone, Copy)]
struct LauncherUi {
    window: qt::Window,
    home: qt::Container,
    search: qt::Input,
    list: qt::List,
    results: qt::Label,
}

struct AppState {
    settings: settings::Settings,
    settings_path: Option<PathBuf>,
    history: History<u64>,
    ui: Option<LauncherUi>,
    catalog: Vec<launcher::Project>,
    matches: Vec<usize>,
    pages: HashMap<usize, qt::Container>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: settings::Settings::default(),
            settings_path: None,
            history: History::new(0, 100),
            ui: None,
            catalog: launcher::catalog(),
            matches: Vec::new(),
            pages: HashMap::new(),
        }
    }
}

thread_local! {
    static STATE: RefCell<AppState> = RefCell::new(AppState::default());
}

fn with_state<R>(read: impl FnOnce(&AppState) -> R) -> R {
    STATE.with(|state| read(&state.borrow()))
}

fn update_state<R>(update: impl FnOnce(&mut AppState) -> R) -> R {
    STATE.with(|state| update(&mut state.borrow_mut()))
}

fn initialize_settings() {
    match settings::settings_path().and_then(|path| {
        let settings = settings::load(&path)?;
        let history = History::new(settings.count, 100);
        Ok((settings, history, path))
    }) {
        Ok((settings, history, path)) => update_state(|state| {
            state.settings = settings;
            state.history = history;
            state.settings_path = Some(path);
        }),
        Err(error) => log::warn!("Settings unavailable; changes will not be saved: {error:#}"),
    }
}

fn save_settings() {
    with_state(|state| {
        if let Some(path) = &state.settings_path
            && let Err(error) = settings::save(path, &state.settings)
        {
            log::warn!("Could not save settings: {error:#}");
        }
    });
}

fn ui() -> LauncherUi {
    with_state(|state| state.ui.expect("Launcher has been initialized"))
}

fn refresh_projects(query: &str) {
    let (matches, labels) = with_state(|state| {
        let matches = launcher::search(&state.catalog, query);
        let labels = matches
            .iter()
            .map(|&i| {
                let project = state.catalog[i];
                format!("{}  ·  {}", project.title, project.description)
            })
            .collect::<Vec<_>>();
        (matches, labels)
    });
    update_state(|state| state.matches = matches);
    let ui = ui();
    ui.list.clear();
    for label in &labels {
        ui.list.add(label, false);
    }
    ui.list.select_first();
    ui.results.set_text(&format!("{} projects", labels.len()));
}

fn back() {
    let ui = ui();
    ui.window.show(ui.home);
    ui.search.focus();
}

fn open_project(row: usize) {
    let entry = with_state(|state| {
        let index = *state.matches.get(row)?;
        Some((
            index,
            state.catalog[index],
            state.pages.get(&index).copied(),
        ))
    });
    let Some((index, project, cached)) = entry else {
        return;
    };
    let window = ui().window;
    let page = cached.unwrap_or_else(|| {
        let page = window.page();
        page.button("← Back to launcher", back);
        page.label(project.title, LabelRole::Heading);
        page.label(project.description, LabelRole::Muted);
        page.on_escape(back);
        (project.build)(window, page);
        update_state(|state| {
            state.pages.insert(index, page);
        });
        page
    });
    window.show(page);
}

fn open_selected() {
    if let Some(row) = ui().list.selected() {
        open_project(row);
    }
}

fn change_count(change: impl FnOnce(&mut History<u64>)) {
    update_state(|state| {
        change(&mut state.history);
        state.settings.count = *state.history.current();
    });
    save_settings();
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
    let results = home.label("Projects", LabelRole::Muted);
    let list = home.list(ListMode::Plain, |event| open_project(event.row));
    home.button("Open selected project", open_selected);
    update_state(|state| {
        state.ui = Some(LauncherUi {
            window,
            home,
            search,
            list,
            results,
        })
    });
    refresh_projects("");
    window.show(home);
    search.focus();
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    initialize_settings();
    let exit_code = qt::run("Monograph Workspace", 720, 540, build_window);
    std::process::exit(exit_code);
}
