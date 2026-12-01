use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
pub struct Filters {
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub published: String,
    #[serde(default, rename = "sortBy")]
    pub sort_by: String,
    #[serde(default)]
    pub direction: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Sort {
    Title, Featured, Created,
}

impl Filters {
    pub fn sort(&self) -> (Sort, bool) {
        let column = match self.sort_by.as_str() {
            "title" => Sort::Title,
            "is_featured" => Sort::Featured,
            "created_at" => Sort::Created,
            _ => return (Sort::Created, true),
        };
        (column, self.direction == "desc")
    }
    pub fn published_only(&self) -> bool {
        matches!(self.published.as_str(), "1" | "true" | "on")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_sort_falls_back_to_latest() {
        let f = Filters { sort_by: "unknown".into(), direction: "asc".into(), ..Default::default() };
        assert_eq!(f.sort(), (Sort::Created, true));
    }
    #[test]
    fn known_sort_defaults_to_ascending() {
        let f = Filters { sort_by: "title".into(), ..Default::default() };
        assert_eq!(f.sort(), (Sort::Title, false));
    }
    #[test]
    fn publication_filter_is_explicit() {
        assert!(!Filters::default().published_only());
        assert!(Filters { published: "1".into(), ..Default::default() }.published_only());
        assert!(!Filters { published: "0".into(), ..Default::default() }.published_only());
    }
}
