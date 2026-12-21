use monograph_rust_qt::qt::{self, Label, LabelRole};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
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

fn update_review(form: &RefCell<Form>, review: &Cell<Option<Label>>) {
    if let Some(label) = review.get() {
        let form = form.borrow();
        label.set_text(&format!(
            "Name: {}\nEmail: {}",
            form.name.trim(),
            form.email.trim()
        ));
    }
}

fn main() {
    let code = qt::run("Qt Components Demo", 640, 480, |window| {
        let page = window.page();
        page.label("Component demos", LabelRole::Heading);
        page.label(
            "Expand a section to explore each control.",
            LabelRole::Muted,
        );
        let status = page.label("No dialog or wizard submitted yet.", LabelRole::Value);
        let accordion = page.accordion(true);

        let overview = accordion.section("Accordion", true);
        overview.label(
            "This section can be collapsed. Open another to close it.",
            LabelRole::Normal,
        );

        let dialog = window.dialog("Confirm a note", 400, 200);
        let body = dialog.body();
        body.label("Enter a note to confirm.", LabelRole::Heading);
        let note = Rc::new(RefCell::new(String::new()));
        let note_input = Rc::clone(&note);
        body.input(
            "Your note",
            move |text| *note_input.borrow_mut() = text,
            || {},
        );
        let buttons = body.row();
        buttons.button("Confirm", move || dialog.accept());
        buttons.button("Cancel", move || dialog.reject());

        let modal = accordion.section("Modal popup", false);
        modal.label(
            "A modal dialog blocks the parent window until it closes.",
            LabelRole::Normal,
        );
        modal.button("Open modal popup", move || {
            if dialog.exec() {
                status.set_text(&format!("Confirmed: {}", note.borrow().trim()));
            } else {
                status.set_text("Modal canceled.");
            }
        });

        let wizard = window.wizard("Contact form");
        let form = Rc::new(RefCell::new(Form::default()));
        let review = Rc::new(Cell::new(None));
        let name_valid = Rc::clone(&form);
        let name_page = wizard.page("Your name", "Enter a name to continue.", move || {
            !name_valid.borrow().name.trim().is_empty()
        });
        let name_form = Rc::clone(&form);
        let name_review = Rc::clone(&review);
        name_page.input(
            "Full name",
            move |text| {
                name_form.borrow_mut().name = text;
                update_review(&name_form, &name_review);
            },
            || {},
        );

        let email_valid = Rc::clone(&form);
        let email_page = wizard.page(
            "Email address",
            "Enter an address such as name@example.com.",
            move || valid_email(&email_valid.borrow().email),
        );
        let email_form = Rc::clone(&form);
        let email_review = Rc::clone(&review);
        email_page.input(
            "Email address",
            move |text| {
                email_form.borrow_mut().email = text;
                update_review(&email_form, &email_review);
            },
            || {},
        );

        let review_page = wizard.page("Review", "Check your details before finishing.", || true);
        review.set(Some(
            review_page.label("Name: \nEmail: ", LabelRole::Normal),
        ));
        update_review(&form, &review);

        let form_section = accordion.section("Form wizard", false);
        form_section.label(
            "Required fields are checked before moving to the next step.",
            LabelRole::Normal,
        );
        form_section.button("Start form wizard", move || {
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
        window.show(page);
    });
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::valid_email;

    #[test]
    fn checks_basic_email_shape() {
        assert!(valid_email("person@example.com"));
        assert!(!valid_email("person"));
        assert!(!valid_email("@example.com"));
        assert!(!valid_email("person@example"));
    }
}
