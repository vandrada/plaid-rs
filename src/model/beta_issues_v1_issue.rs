use serde::{Serialize, Deserialize};
use super::{
    BetaIssuesV1IssueAttribution, BetaIssuesV1IssueBehavior, BetaIssuesV1IssueImpact,
    BetaIssuesV1IssueResolutionEvent, BetaIssuesV1IssueSeverity, BetaIssuesV1IssueStatus,
    BetaIssuesV1IssueType, Products,
};
///A customer-facing institution issue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1Issue {
    ///The Plaid products affected by the issue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub affected_products: Vec<Products>,
    ///The party responsible for resolving an issue.
    pub attribution: BetaIssuesV1IssueAttribution,
    ///The customer-visible effects of the issue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub behaviors: Vec<BetaIssuesV1IssueBehavior>,
    ///A customer-facing explanation of the issue.
    pub description: String,
    ///The time the issue ended, or null while it remains active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The estimated resolution time, or null when no estimate is available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_resolution_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The client-specific impact of an error issue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impact: Option<BetaIssuesV1IssueImpact>,
    ///The identifier of the institution affected by the issue.
    pub institution_id: String,
    ///The name of the institution affected by the issue.
    pub institution_name: String,
    ///The API error code associated with the issue if available. Always null or non-null together with `issue_error_type`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_error_code: Option<String>,
    ///The API error type associated with the issue if available. Mirrors the `error_type` field on `PlaidError` returned on error responses and is safe for programmatic use. Always null or non-null together with `issue_error_code`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue_error_type: Option<String>,
    ///The customer-visible identifier of the issue.
    pub issue_id: String,
    ///The customer-facing category of an issue.
    pub issue_type: BetaIssuesV1IssueType,
    ///Resolution events recorded for the issue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resolution_log: Vec<BetaIssuesV1IssueResolutionEvent>,
    ///The customer-facing severity of an issue.
    pub severity: BetaIssuesV1IssueSeverity,
    ///The time the issue began, or null when it is unknown. Only populated for incidents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The customer-facing resolution state of an issue.
    pub status: BetaIssuesV1IssueStatus,
    ///Guidance for an end user affected by the issue, or null when no guidance is available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_guidance: Option<String>,
}
impl std::fmt::Display for BetaIssuesV1Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
