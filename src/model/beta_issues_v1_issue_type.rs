use serde::{Serialize, Deserialize};
///The customer-facing category of an issue.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueType {
    #[serde(rename = "ERROR")]
    Error,
}
