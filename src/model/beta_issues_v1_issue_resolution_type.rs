use serde::{Serialize, Deserialize};
///How an issue was considered resolved. `MANUAL_RESOLUTION` indicates Plaid's engineering team has reviewed the issue and mitigated its impact. Issues that are manually resolved may still have a small number of occurrences. `AUTOMATED_RESOLUTION` indicates the error has not recently occurred and was automatically closed.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueResolutionType {
    #[serde(rename = "MANUAL_RESOLUTION")]
    ManualResolution,
    #[serde(rename = "AUTOMATED_RESOLUTION")]
    AutomatedResolution,
}
