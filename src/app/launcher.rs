//! Launcher project registry and fuzzy search.

use crate::utilities::fuzzy_rank;

/// A launcher entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Project {
    Counter,
    Todo,
    Calendar,
}

impl Project {
    pub const ALL: [Project; 3] = [Project::Counter, Project::Todo, Project::Calendar];

    pub fn id(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Todo => "todo",
            Self::Calendar => "calendar",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Counter => "Counter",
            Self::Todo => "Todo",
            Self::Calendar => "Monthly Calendar",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Counter => "Track a number with undo and redo.",
            Self::Todo => "Add tasks and check them off.",
            Self::Calendar => "Browse months and pick a date.",
        }
    }
}

pub fn search(query: &str) -> Vec<Project> {
    let projects = Project::ALL;
    let query_trimmed = query.trim();
    if query_trimmed.is_empty() {
        return projects.to_vec();
    }

    let mut indices = fuzzy_rank(query_trimmed, &projects, |project| project.title());
    for index in fuzzy_rank(query_trimmed, &projects, |project| project.description()) {
        if !indices.contains(&index) {
            indices.push(index);
        }
    }

    // Fallback: case-insensitive substring match for queries that don't fuzzy-match well
    // (for example multi-word phrases like "manage tasks").
    let needle = query_trimmed.to_ascii_lowercase();
    for (index, project) in projects.iter().enumerate() {
        if indices.contains(&index) {
            continue;
        }
        let haystack = format!(
            "{} {}",
            project.title().to_ascii_lowercase(),
            project.description().to_ascii_lowercase()
        );
        if haystack.contains(&needle)
            || needle
                .split_whitespace()
                .filter(|part| part.len() >= 3)
                .any(|part| haystack.contains(part))
        {
            indices.push(index);
        }
    }

    indices.into_iter().map(|index| projects[index]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_lists_all_projects() {
        assert_eq!(search("").len(), 3);
        assert_eq!(
            search(""),
            vec![Project::Counter, Project::Todo, Project::Calendar]
        );
    }

    #[test]
    fn fuzzy_search_finds_projects() {
        assert_eq!(search("cnt"), vec![Project::Counter]);
        assert_eq!(search("cal"), vec![Project::Calendar]);
        assert_eq!(search("manage tasks"), vec![Project::Todo]);
        assert!(search("xyz").is_empty());
    }

    #[test]
    fn project_ids_are_unique() {
        let mut ids: Vec<_> = Project::ALL.iter().map(|project| project.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Project::ALL.len());
    }
}
