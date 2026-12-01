use serde::{Serialize, Deserialize};
use super::PlaidLendScoreVersion;
///Defines configuration options to generate the LendScore
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportCreateLendScoreOptions {
    ///The version of the LendScore to use. Required if using LendScore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lend_score_version: Option<PlaidLendScoreVersion>,
}
impl std::fmt::Display for CraCheckReportCreateLendScoreOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
