use crate::launcher::Project;
use monograph_rust_qt::qt::{Container, Label, LabelRole, Window};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

pub const PROJECT: Project = Project {
    title: "Form Wizard",
    description: "Complete a validated contact form.",
    order: 60,
    build,
};

#[derive(Default)]
struct Form {
    name: String,
    email: String,
}

fn valid_email(value: &str) -> bool {
    let value = value.trim();
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@')
        && !value.chars().any(char::is_whitespace)
}

fn review(form: &RefCell<Form>, label: &Cell<Option<Label>>) {
    if let Some(label) = label.get() {
        let form = form.borrow();
        label.set_text(&format!(
            "Name: {}\nEmail: {}",
            form.name.trim(),
            form.email.trim()
        ));
    }
}

fn build(window: Window, page: Container) {
    let status = page.label("No form submitted.", LabelRole::Value);
    let wizard = window.wizard("Contact form");
    let form = Rc::new(RefCell::new(Form::default()));
    let summary = Rc::new(Cell::new(None));
    let validation = Rc::clone(&form);
    let name = wizard.page("Your name", "Enter a name to continue.", move || {
        !validation.borrow().name.trim().is_empty()
    });
    let input = Rc::clone(&form);
    let label = Rc::clone(&summary);
    name.input(
        "Full name",
        move |text| {
            input.borrow_mut().name = text;
            review(&input, &label);
        },
        || {},
    );
    let validation = Rc::clone(&form);
    let email = wizard.page(
        "Email address",
        "Enter an address such as name@example.com.",
        move || valid_email(&validation.borrow().email),
    );
    let input = Rc::clone(&form);
    let label = Rc::clone(&summary);
    email.input(
        "Email address",
        move |text| {
            input.borrow_mut().email = text;
            review(&input, &label);
        },
        || {},
    );
    let last = wizard.page("Review", "Check your details before finishing.", || true);
    summary.set(Some(last.label("Name: \nEmail: ", LabelRole::Normal)));
    review(&form, &summary);
    page.button("Start form wizard", move || {
        if wizard.exec() {
            let form = form.borrow();
            status.set_text(&format!(
                "Submitted: {} · {}",
                form.name.trim(),
                form.email.trim()
            ));
        } else {
            status.set_text("Wizard canceled.");
        }
    });
    page.stretch();
}

#[cfg(test)]
mod tests {
    use super::valid_email;
    #[test]
    fn checks_basic_email_shape() {
        assert!(valid_email("person@example.com"));
        assert!(!valid_email("person@example"));
        assert!(!valid_email("@example.com"));
    }
}
