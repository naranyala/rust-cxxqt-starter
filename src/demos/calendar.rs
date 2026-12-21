use crate::{launcher::Project, save_settings, update_state, with_state};
use monograph_rust_qt::qt::{Container, LabelRole, Window};

pub const PROJECT: Project = Project {
    title: "Monthly Calendar",
    description: "Browse months and pick a date.",
    order: 30,
    build,
};

fn build(_: Window, page: Container) {
    let date = page.label("Selected date", LabelRole::Value);
    let selected = with_state(|state| state.settings.selected_date.clone().unwrap_or_default());
    let calendar = page.calendar(&selected, move |text| {
        date.set_text(&format!("Selected date: {text}"));
        let changed = update_state(|state| {
            if state.settings.selected_date.as_ref() == Some(&text) {
                return false;
            }
            state.settings.selected_date = Some(text);
            true
        });
        if changed {
            save_settings();
        }
    });
    calendar.notify();
}
