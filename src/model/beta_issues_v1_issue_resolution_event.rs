use serde::{Serialize, Deserialize};
use super::BetaIssuesV1IssueResolutionType;
///A recorded reduction in the impact of an issue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaIssuesV1IssueResolutionEvent {
    pub resolution_time: chrono::DateTime<chrono::Utc>,
    ///How an issue was considered resolved. `MANUAL_RESOLUTION` indicates Plaid's engineering team has reviewed the issue and mitigated its impact. Issues that are manually resolved may still have a small number of occurrences. `AUTOMATED_RESOLUTION` indicates the error has not recently occurred and was automatically closed.
    #[serde(rename = "type")]
    pub type_: BetaIssuesV1IssueResolutionType,
}
impl std::fmt::Display for BetaIssuesV1IssueResolutionEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
