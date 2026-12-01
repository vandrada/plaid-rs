use serde::{Serialize, Deserialize};
///The client-specific impact of an error issue.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetaIssuesV1IssueImpact {
    pub affected_existing_item_count: i64,
    pub affected_new_item_count: i64,
}
impl std::fmt::Display for BetaIssuesV1IssueImpact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
