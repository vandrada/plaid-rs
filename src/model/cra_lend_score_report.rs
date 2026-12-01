use serde::{Serialize, Deserialize};
use super::LendScore;
///Contains data for the CRA LendScore Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraLendScoreReport {
    ///The time when the report was generated.
    pub generated_time: chrono::DateTime<chrono::Utc>,
    ///The results of the LendScore
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lend_score: Option<LendScore>,
    ///The unique identifier associated with the report object.
    pub report_id: String,
}
impl std::fmt::Display for CraLendScoreReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
