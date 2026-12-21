use crate::{launcher::Project, save_settings, settings::Todo, update_state, with_state};
use monograph_rust_qt::qt::{Container, Input, List, ListMode, Window};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub const PROJECT: Project = Project {
    title: "Todo",
    description: "Add, complete, and delete tasks.",
    order: 20,
    build,
};

fn refresh(list: List) {
    let tasks = with_state(|state| {
        state
            .settings
            .todos
            .iter()
            .map(|task| (task.text.clone(), task.done))
            .collect::<Vec<_>>()
    });
    list.clear();
    for (text, done) in tasks {
        list.add(&text, done);
    }
}

fn add(draft: &RefCell<String>, controls: &Cell<Option<(Input, List)>>) {
    let text = draft.borrow().trim().to_owned();
    if text.is_empty() {
        return;
    }
    update_state(|state| state.settings.todos.push(Todo { text, done: false }));
    draft.borrow_mut().clear();
    let (input, list) = controls.get().expect("Todo controls initialized");
    input.clear();
    input.focus();
    refresh(list);
    save_settings();
}

fn build(_: Window, page: Container) {
    let draft = Rc::new(RefCell::new(String::new()));
    let controls = Rc::new(Cell::new(None));
    let input_draft = Rc::clone(&draft);
    let submit_draft = Rc::clone(&draft);
    let submit_controls = Rc::clone(&controls);
    let input = page.input(
        "Enter a new task…",
        move |text| *input_draft.borrow_mut() = text,
        move || add(&submit_draft, &submit_controls),
    );
    let button_draft = Rc::clone(&draft);
    let button_controls = Rc::clone(&controls);
    page.button("Add task", move || add(&button_draft, &button_controls));
    let list = page.list(ListMode::Checkable, |event| {
        let changed = update_state(|state| {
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
    controls.set(Some((input, list)));
    page.button("Delete selected task", move || {
        let Some(row) = list.selected() else {
            return;
        };
        let deleted = update_state(|state| {
            if row >= state.settings.todos.len() {
                return false;
            }
            state.settings.todos.remove(row);
            true
        });
        if deleted {
            refresh(list);
            save_settings();
        }
    });
    refresh(list);
}
