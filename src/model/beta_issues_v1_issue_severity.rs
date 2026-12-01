use serde::{Serialize, Deserialize};
///The customer-facing severity of an issue.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueSeverity {
    #[serde(rename = "CRITICAL")]
    Critical,
    #[serde(rename = "HIGH")]
    High,
    #[serde(rename = "MEDIUM")]
    Medium,
    #[serde(rename = "LOW")]
    Low,
}
