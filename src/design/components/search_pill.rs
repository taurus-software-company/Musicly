// src/design/components/search_pill.rs

use crate::design::tokens::IconTokens;

/// A search pill (input) with defined states and styles.
///
/// States: Default · Focus · Filled
/// Styles: Border → accent · 3px ring · Fill → bg/elevated · accent/soft
pub struct SearchPill {
    pub icon: IconTokens,
    pub placeholder: String,
    pub states: Vec<String>,
    pub border: String,
    pub fill: String,
}

impl SearchPill {
    pub fn new(icon: IconTokens, placeholder: String, states: Vec<String>, border: String, fill: String) -> Self {
        SearchPill {
            icon,
            placeholder,
            states,
            border,
            fill,
        }
    }

    pub fn states(&self) -> &[String] {
        &self.states
    }

    pub fn border(&self) -> &String {
        &self.border
    }

    pub fn fill(&self) -> &String {
        &self.fill
    }
}

impl SearchPill {
    pub fn default() -> Self {
        SearchPill {
            icon: IconTokens {
                size: 16,
                stroke: 1.8,
                cap: "round · Join: round",
            },
            placeholder: "Search songs, artists, tabs…",
            states: vec!["Default", "Focus", "Filled"],
            border: "border/default",
            fill: "bg/elevated",
        }
    }

    pub fn focus() -> Self {
        SearchPill {
            icon: IconTokens {
                size: 16,
                stroke: 1.8,
                cap: "round · Join: round",
            },
            placeholder: "Search songs, artists, tabs…",
            states: vec!["Focus", "Filled"],
            border: "border/active",
            fill: "accent/soft",
        }
    }

    pub fn filled() -> Self {
        SearchPill {
            icon: IconTokens {
                size: 16,
                stroke: 1.8,
                cap: "round · Join: round",
            },
            placeholder: "Search songs, artists, tabs…",
            states: vec!["Filled", "Filled"],
            border: "border/default",
            fill: "accent/primary",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_state() {
        let pill = SearchPill::default();
        assert_eq!(pill.states(), vec!["Default", "Focus", "Filled"]);
        assert_eq!(pill.border(), "border/default");
        assert_eq!(pill.fill(), "bg/elevated");
    }

    #[test]
    fn test_focus_state() {
        let pill = SearchPill::focus();
        assert_eq!(pill.states(), vec!["Focus", "Filled"]);
        assert_eq!(pill.border(), "border/active");
        assert_eq!(pill.fill(), "accent/soft");
    }

    #[test]
    fn test_filled_state() {
        let pill = SearchPill::filled();
        assert_eq!(pill.states(), vec!["Filled", "Filled"]);
        assert_eq!(pill.border(), "border/default");
        assert_eq!(pill.fill(), "accent/primary");
    }
}