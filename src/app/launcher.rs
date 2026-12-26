//! Launcher project registry and fuzzy search.

use crate::utilities::fuzzy_rank;

/// A launcher entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Project {
    Counter,
    Todo,
    Calendar,
    Reactive,
    ReactiveApi,
}

impl Project {
    pub const ALL: [Project; 5] = [
        Project::Counter,
        Project::Todo,
        Project::Calendar,
        Project::Reactive,
        Project::ReactiveApi,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Todo => "todo",
            Self::Calendar => "calendar",
            Self::Reactive => "reactive",
            Self::ReactiveApi => "reactive-api",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Counter => "Counter",
            Self::Todo => "Todo",
            Self::Calendar => "Monthly Calendar",
            Self::Reactive => "Signal Reactivity",
            Self::ReactiveApi => "Reactive API Showcase",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Counter => "Track a number with undo and redo.",
            Self::Todo => "Add tasks and check them off.",
            Self::Calendar => "Browse months and pick a date.",
            Self::Reactive => "Reactive signals, computed values, effects, and batching.",
            Self::ReactiveApi => "Writable, watch, cleanups, transactions, and introspection.",
        }
    }

    /// QML page file that backs this launcher entry.
    ///
    /// Every project must have a page in `qml/pages/` that `qml/Main.qml`
    /// routes to; the tests below enforce that contract.
    pub fn page(self) -> &'static str {
        match self {
            Self::Counter => "qml/pages/Counter.qml",
            Self::Todo => "qml/pages/Todo.qml",
            Self::Calendar => "qml/pages/Calendar.qml",
            Self::Reactive => "qml/pages/Reactive.qml",
            Self::ReactiveApi => "qml/pages/ReactiveApi.qml",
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
    // Descriptions are only fuzzied when no title matched, so short queries
    // like "cnt" don't get polluted by loose subsequence matches in prose.
    if indices.is_empty() {
        indices = fuzzy_rank(query_trimmed, &projects, |project| project.description());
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
        assert_eq!(
            search(""),
            vec![
                Project::Counter,
                Project::Todo,
                Project::Calendar,
                Project::Reactive,
                Project::ReactiveApi,
            ]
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
    fn demo_projects_are_searchable() {
        let reactive = search("reactive");
        assert!(reactive.contains(&Project::Reactive));
        assert!(reactive.contains(&Project::ReactiveApi));
        assert!(search("signals").contains(&Project::Reactive));
        assert!(search("showcase").contains(&Project::ReactiveApi));
    }

    /// Contract between the launcher registry and the QML shell: every project
    /// must have a page file and `qml/Main.qml` must both route its id in
    /// `openProject()` and map it in `pageIndex()`.
    #[test]
    fn every_project_is_routed_and_hosted_by_main_qml() {
        let main = std::fs::read_to_string("qml/Main.qml")
            .expect("qml/Main.qml should be readable from the crate root");
        for project in Project::ALL {
            let id = format!("\"{}\"", project.id());
            assert!(
                main.matches(&id).count() >= 2,
                "project id {id} must appear in both openProject() and pageIndex() of Main.qml"
            );

            let page = std::path::Path::new(project.page());
            assert!(
                page.exists(),
                "missing page file {} for project {}",
                project.page(),
                project.id()
            );
            let component = page
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("page file name should be UTF-8");
            assert!(
                main.contains(&format!("{component} {{")),
                "Main.qml must instantiate the {component} page component"
            );
        }
    }

    #[test]
    fn project_ids_are_unique() {
        let mut ids: Vec<_> = Project::ALL.iter().map(|project| project.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Project::ALL.len());
    }
}
