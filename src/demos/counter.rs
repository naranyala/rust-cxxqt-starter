use crate::{change_count, launcher::Project, with_state};
use monograph_rust_qt::{
    qt::{Button, Container, Label, LabelRole, Window},
    utilities::History,
};
use std::{cell::Cell, rc::Rc};

pub const PROJECT: Project = Project {
    title: "Counter",
    description: "Track a number with undo and redo.",
    order: 10,
    build,
};

#[derive(Clone, Copy)]
struct Controls {
    value: Label,
    undo: Button,
    redo: Button,
}

fn refresh(controls: Controls) {
    let (count, undo, redo) = with_state(|state| {
        (
            state.settings.count,
            state.history.can_undo(),
            state.history.can_redo(),
        )
    });
    controls.value.set_text(&count.to_string());
    controls.undo.set_enabled(undo);
    controls.redo.set_enabled(redo);
}

fn apply(controls: &Cell<Option<Controls>>, change: impl FnOnce(&mut History<u64>)) {
    change_count(change);
    refresh(controls.get().expect("Counter controls initialized"));
}

fn build(_: Window, page: Container) {
    let value = page.label("0", LabelRole::Value);
    let controls = Rc::new(Cell::new(None));
    let row = page.row();
    let state = Rc::clone(&controls);
    row.button("Increment", move || {
        apply(&state, |h| h.record(h.current().saturating_add(1)))
    });
    let state = Rc::clone(&controls);
    row.button("Decrement", move || {
        apply(&state, |h| h.record(h.current().saturating_sub(1)))
    });
    let state = Rc::clone(&controls);
    row.button("Reset to zero", move || apply(&state, |h| h.record(0)));
    let row = page.row();
    let state = Rc::clone(&controls);
    let undo = row.button("Undo", move || {
        apply(&state, |h| {
            h.undo();
        })
    });
    let state = Rc::clone(&controls);
    let redo = row.button("Redo", move || {
        apply(&state, |h| {
            h.redo();
        })
    });
    let controls_value = Controls { value, undo, redo };
    controls.set(Some(controls_value));
    refresh(controls_value);
    page.stretch();
}
