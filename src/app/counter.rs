//! Counter state with bounded undo/redo history.

use crate::utilities::History;

/// Maximum number of undo steps retained in memory.
pub const HISTORY_LIMIT: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counter {
    history: History<u64>,
}

impl Counter {
    pub fn new(initial: u64) -> Self {
        Self {
            history: History::new(initial, HISTORY_LIMIT),
        }
    }

    pub fn value(&self) -> u64 {
        *self.history.current()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn increment(&mut self) -> bool {
        self.record(self.value().saturating_add(1))
    }

    pub fn decrement(&mut self) -> bool {
        self.record(self.value().saturating_sub(1))
    }

    pub fn reset(&mut self) -> bool {
        self.record(0)
    }

    pub fn undo(&mut self) -> bool {
        self.history.undo()
    }

    pub fn redo(&mut self) -> bool {
        self.history.redo()
    }

    fn record(&mut self, value: u64) -> bool {
        if value == self.value() {
            return false;
        }
        self.history.record(value);
        true
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_decrement_and_reset() {
        let mut counter = Counter::new(0);
        assert!(counter.increment());
        assert_eq!(counter.value(), 1);
        assert!(counter.decrement());
        assert_eq!(counter.value(), 0);
        assert!(!counter.decrement());
        assert_eq!(counter.value(), 0);
        assert!(counter.increment());
        assert!(counter.reset());
        assert_eq!(counter.value(), 0);
        assert!(!counter.reset());
    }

    #[test]
    fn saturating_edges() {
        let mut counter = Counter::new(u64::MAX);
        assert!(!counter.increment());
        assert_eq!(counter.value(), u64::MAX);

        let mut counter = Counter::new(0);
        assert!(!counter.decrement());
        assert_eq!(counter.value(), 0);
    }

    #[test]
    fn undo_redo_history_is_bounded() {
        let mut counter = Counter::new(0);
        for expected in 1..=(HISTORY_LIMIT as u64 + 5) {
            assert!(counter.increment());
            assert_eq!(counter.value(), expected);
        }
        while counter.undo() {}
        assert_eq!(counter.value(), 5);
        assert!(counter.redo());
        assert_eq!(counter.value(), 6);
        assert!(counter.increment());
        assert!(!counter.can_redo());
        assert_eq!(counter.value(), 7);
    }
}
