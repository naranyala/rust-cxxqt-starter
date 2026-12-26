//! Todo list domain logic.

use super::settings::Todo;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TodoList {
    todos: Vec<Todo>,
}

impl TodoList {
    pub fn new(todos: Vec<Todo>) -> Self {
        Self { todos }
    }

    pub fn todos(&self) -> &[Todo] {
        &self.todos
    }

    pub fn len(&self) -> usize {
        self.todos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.todos.is_empty()
    }

    /// Add a trimmed, non-empty task. Returns `false` when the input is blank.
    pub fn add(&mut self, text: &str) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        self.todos.push(Todo {
            text: text.to_owned(),
            done: false,
        });
        true
    }

    /// Set the completion state of an existing task. Returns `true` if it changed.
    pub fn set_done(&mut self, row: usize, done: bool) -> bool {
        let Some(todo) = self.todos.get_mut(row) else {
            return false;
        };
        if todo.done == done {
            return false;
        }
        todo.done = done;
        true
    }

    /// Remove an existing task by row. Returns `true` if a task was removed.
    pub fn remove(&mut self, row: usize) -> bool {
        if row >= self.todos.len() {
            return false;
        }
        self.todos.remove(row);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(text: &str, done: bool) -> Todo {
        Todo {
            text: text.to_owned(),
            done,
        }
    }

    #[test]
    fn add_trims_and_ignores_blank() {
        let mut todos = TodoList::default();
        assert!(!todos.add("   "));
        assert!(todos.add("  Buy milk  "));
        assert_eq!(todos.todos().len(), 1);
        assert_eq!(todos.todos()[0].text, "Buy milk");
        assert!(!todos.todos()[0].done);
    }

    #[test]
    fn toggle_and_remove_bounds_checked() {
        let mut todos = TodoList::new(vec![task("One", false), task("Two", true)]);
        assert!(todos.set_done(0, true));
        assert!(!todos.set_done(0, true));
        assert!(todos.todos()[0].done);
        assert!(!todos.set_done(9, false));
        assert!(todos.remove(0));
        assert_eq!(todos.todos(), &[task("Two", true)]);
        assert!(!todos.remove(9));
        assert!(!todos.remove(1));
    }
}
