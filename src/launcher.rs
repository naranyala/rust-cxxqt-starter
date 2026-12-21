use monograph_rust_qt::{
    qt::{Container, Window},
    utilities::fuzzy_rank,
};

/// A launcher entry. Each file in src/demos exports one PROJECT.
#[derive(Clone, Copy)]
pub struct Project {
    pub title: &'static str,
    pub description: &'static str,
    pub order: u16,
    pub build: fn(Window, Container),
}

include!(concat!(env!("OUT_DIR"), "/demo_registry.rs"));

pub fn catalog() -> Vec<Project> {
    let mut projects = discovered();
    projects.sort_by_key(|project| (project.order, project.title));
    projects
}

pub fn search(projects: &[Project], query: &str) -> Vec<usize> {
    let mut indices = fuzzy_rank(query, projects, |project| project.title);
    for index in fuzzy_rank(query, projects, |project| project.description) {
        if !indices.contains(&index) {
            indices.push(index);
        }
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_demos_are_discovered() {
        let projects = catalog();
        for title in [
            "Counter",
            "Todo",
            "Monthly Calendar",
            "Accordion",
            "Modal Popup",
            "Form Wizard",
        ] {
            assert!(
                projects.iter().any(|project| project.title == title),
                "Missing {title}"
            );
        }
        assert_eq!(search(&projects, "").len(), projects.len());
    }

    #[test]
    fn fuzzy_search_finds_demos() {
        let projects = catalog();
        let titles = |query| {
            search(&projects, query)
                .into_iter()
                .map(|i| projects[i].title)
                .collect::<Vec<_>>()
        };
        assert_eq!(titles("cnt")[0], "Counter");
        assert_eq!(titles("cal")[0], "Monthly Calendar");
        assert_eq!(titles("wzrd")[0], "Form Wizard");
        assert!(titles("xyz").is_empty());
    }
}
