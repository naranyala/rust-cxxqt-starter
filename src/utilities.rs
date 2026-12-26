//! Application-independent helpers for desktop projects.
use anyhow::{Context, Result};
use directories::ProjectDirs;
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    cmp::Reverse,
    fs,
    io::Write,
    marker::PhantomData,
    path::{Path, PathBuf},
};

/// Find a file in the platform's application configuration directory.
pub fn config_path(
    qualifier: &str,
    organization: &str,
    application: &str,
    file: &str,
) -> Result<PathBuf> {
    let dirs = ProjectDirs::from(qualifier, organization, application)
        .context("Could not determine the application configuration directory")?;
    Ok(dirs.config_dir().join(file))
}

/// A typed JSON file store. Missing files load as the type's default value.
pub struct JsonStore<T> {
    path: PathBuf,
    _type: PhantomData<T>,
}

impl<T> JsonStore<T> {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            _type: PhantomData,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl<T: DeserializeOwned + Default> JsonStore<T> {
    pub fn load(&self) -> Result<T> {
        match fs::read(&self.path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .with_context(|| format!("Invalid JSON in {}", self.path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
            Err(error) => {
                Err(error).with_context(|| format!("Could not read {}", self.path.display()))
            }
        }
    }
}

impl<T: Serialize> JsonStore<T> {
    /// Write via a temporary file in the same directory and replace the target.
    pub fn save(&self, value: &T) -> Result<()> {
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).context("Could not create configuration directory")?;
        let mut file =
            tempfile::NamedTempFile::new_in(parent).context("Could not create temporary file")?;
        serde_json::to_writer_pretty(&mut file, value).context("Could not encode JSON")?;
        file.flush().context("Could not flush JSON")?;
        file.persist(&self.path)
            .map_err(|error| error.error)
            .with_context(|| format!("Could not replace {}", self.path.display()))?;
        Ok(())
    }
}

/// Return matching item indices in descending fuzzy-score order.
pub fn fuzzy_rank<T, S: AsRef<str>>(query: &str, items: &[T], key: impl Fn(&T) -> S) -> Vec<usize> {
    let query = query.trim();
    if query.is_empty() {
        return (0..items.len()).collect();
    }
    let matcher = SkimMatcherV2::default();
    let mut matches: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            matcher
                .fuzzy_match(key(item).as_ref(), query)
                .map(|score| (index, score))
        })
        .collect();
    matches.sort_by_key(|(_, score)| Reverse(*score));
    matches.into_iter().map(|(index, _)| index).collect()
}

/// Bounded undo and redo history for a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History<T> {
    current: T,
    undo: Vec<T>,
    redo: Vec<T>,
    limit: usize,
}

impl<T: Clone + PartialEq> History<T> {
    pub fn new(initial: T, limit: usize) -> Self {
        Self {
            current: initial,
            undo: Vec::new(),
            redo: Vec::new(),
            limit,
        }
    }

    pub fn current(&self) -> &T {
        &self.current
    }
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn record(&mut self, value: T) {
        if self.current == value {
            return;
        }
        let previous = std::mem::replace(&mut self.current, value);
        self.undo.push(previous);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.current, previous));
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(std::mem::replace(&mut self.current, next));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_bounds_and_branches() {
        let mut history = History::new(0, 2);
        for value in 1..=3 {
            history.record(value);
        }
        assert!(history.undo());
        assert!(history.undo());
        assert!(!history.undo());
        assert_eq!(*history.current(), 1);
        assert!(history.redo());
        history.record(9);
        assert!(!history.can_redo());
    }

    #[test]
    fn fuzzy_rank_preserves_empty_query_order() {
        let items = ["Calendar", "Counter", "Todo"];
        assert_eq!(fuzzy_rank("", &items, |item| *item), vec![0, 1, 2]);
        assert_eq!(fuzzy_rank("cnt", &items, |item| *item), vec![1]);
    }
}
