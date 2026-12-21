use monograph_rust_qt::utilities::fuzzy_rank;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Project {
    Counter,
    Todo,
    Calendar,
}

impl Project {
    pub fn title(self) -> &'static str {
        match self {
            Self::Counter => "Counter",
            Self::Todo => "Todo",
            Self::Calendar => "Monthly Calendar",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Counter => "Track a number",
            Self::Todo => "Manage tasks",
            Self::Calendar => "Pick a date",
        }
    }
}

pub fn search(query: &str) -> Vec<Project> {
    let projects = [Project::Counter, Project::Todo, Project::Calendar];
    let mut indices = fuzzy_rank(query, &projects, |project| project.title());
    for index in fuzzy_rank(query, &projects, |project| project.description()) {
        if !indices.contains(&index) {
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
    }

    #[test]
    fn fuzzy_search_finds_projects() {
        assert_eq!(search("cnt"), vec![Project::Counter]);
        assert_eq!(search("cal"), vec![Project::Calendar]);
        assert!(search("xyz").is_empty());
    }
}
