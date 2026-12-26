//! Calendar selection state.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Calendar {
    selected_date: Option<String>,
}

impl Calendar {
    /// Create the state from a persisted selection.
    ///
    /// An existing value is kept even if legacy settings contain a value that
    /// does not match the current validator, so loading never loses data.
    pub fn new(selected_date: Option<String>) -> Self {
        Self { selected_date }
    }

    pub fn selected_date(&self) -> Option<&str> {
        self.selected_date.as_deref()
    }

    /// Select an ISO (`YYYY-MM-DD`) date.
    ///
    /// Returns `true` only when the date is valid and different from the
    /// current selection.
    pub fn set_selected_date(&mut self, value: &str) -> bool {
        if !iso_date_is_valid(value) {
            return false;
        }
        if self.selected_date.as_deref() == Some(value) {
            return false;
        }
        self.selected_date = Some(value.to_owned());
        true
    }
}

/// Validate a calendar date in `YYYY-MM-DD` form.
pub fn iso_date_is_valid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let Some(year) = value[0..4].parse::<i32>().ok() else {
        return false;
    };
    let Some(month) = value[5..7].parse::<i32>().ok() else {
        return false;
    };
    let Some(day) = value[8..10].parse::<i32>().ok() else {
        return false;
    };
    if year < 1 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_iso_dates() {
        assert!(iso_date_is_valid("2024-02-29"));
        assert!(iso_date_is_valid("2000-02-29"));
        assert!(iso_date_is_valid("2026-12-31"));
        assert!(!iso_date_is_valid("2023-02-29"));
        assert!(!iso_date_is_valid("1900-02-29"));
        assert!(!iso_date_is_valid("2026-13-01"));
        assert!(!iso_date_is_valid("2026-00-10"));
        assert!(!iso_date_is_valid("2026-04-31"));
        assert!(!iso_date_is_valid("2026-1-01"));
        assert!(!iso_date_is_valid("2026/01/01"));
        assert!(!iso_date_is_valid("0000-01-01"));
        assert!(!iso_date_is_valid(""));
    }

    #[test]
    fn saves_only_real_changes() {
        let mut calendar = Calendar::default();
        assert!(!calendar.set_selected_date("not-a-date"));
        assert_eq!(calendar.selected_date(), None);
        assert!(calendar.set_selected_date("2026-12-21"));
        assert!(!calendar.set_selected_date("2026-12-21"));
        assert!(!calendar.set_selected_date("2026-02-30"));
        assert_eq!(calendar.selected_date(), Some("2026-12-21"));
    }
}
