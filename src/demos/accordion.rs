use crate::launcher::Project;
use monograph_rust_qt::qt::{Container, LabelRole, Window};

pub const PROJECT: Project = Project {
    title: "Accordion",
    description: "Explore collapsible sections.",
    order: 40,
    build,
};

fn build(_: Window, page: Container) {
    let status = page.label("Choose a section.", LabelRole::Muted);
    let accordion = page.accordion(true);
    let first = accordion.section("Overview", true);
    first.label("Only one section stays open at a time.", LabelRole::Normal);
    let second = accordion.section("Preferences", false);
    second.label("Choose a sample preference.", LabelRole::Normal);
    second.button("Use light theme", move || {
        status.set_text("Selected light theme.")
    });
    second.button("Use dark theme", move || {
        status.set_text("Selected dark theme.")
    });
    let third = accordion.section("About", false);
    third.label(
        "Each section holds ordinary Qt controls.",
        LabelRole::Normal,
    );
    page.stretch();
}
