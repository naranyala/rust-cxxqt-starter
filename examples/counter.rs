use monograph_rust_qt::qt::{self, LabelRole};
use std::{cell::Cell, rc::Rc};

fn main() {
    let code = qt::run("Counter example", 400, 260, |window| {
        let page = window.page();
        page.label("Counter", LabelRole::Heading);
        let value = page.label("0", LabelRole::Value);
        let count = Rc::new(Cell::new(0_u64));
        let controls = page.row();

        let increment = Rc::clone(&count);
        controls.button("Increment", move || {
            increment.set(increment.get().saturating_add(1));
            value.set_text(&increment.get().to_string());
        });

        controls.button("Reset", move || {
            count.set(0);
            value.set_text("0");
        });
        page.stretch();
        window.show(page);
    });
    std::process::exit(code);
}
