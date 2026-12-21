use crate::launcher::Project;
use monograph_rust_qt::qt::{Container, LabelRole, Window};
use std::{cell::RefCell, rc::Rc};

pub const PROJECT: Project = Project {
    title: "Modal Popup",
    description: "Confirm a note in a modal dialog.",
    order: 50,
    build,
};

fn build(window: Window, page: Container) {
    let status = page.label("No note confirmed.", LabelRole::Value);
    let dialog = window.dialog("Confirm a note", 400, 200);
    let body = dialog.body();
    body.label("Enter a note to confirm.", LabelRole::Normal);
    let note = Rc::new(RefCell::new(String::new()));
    let input = Rc::clone(&note);
    body.input("Your note", move |text| *input.borrow_mut() = text, || {});
    let buttons = body.row();
    buttons.button("Confirm", move || dialog.accept());
    buttons.button("Cancel", move || dialog.reject());
    page.button("Open modal popup", move || {
        if dialog.exec() {
            status.set_text(&format!("Confirmed: {}", note.borrow().trim()));
        } else {
            status.set_text("Modal canceled.");
        }
    });
    page.stretch();
}
