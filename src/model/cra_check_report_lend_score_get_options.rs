use serde::{Serialize, Deserialize};
use super::PlaidLendScoreVersion;
///Deprecated. This field is no longer accepted for new clients (created on or after 2026-07-01). New clients should specify required products when creating the Consumer Report. Existing integrations may continue to pass `options`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportLendScoreGetOptions {
    ///The version of the LendScore to use. Required if using LendScore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lend_score_version: Option<PlaidLendScoreVersion>,
}
impl std::fmt::Display for CraCheckReportLendScoreGetOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
