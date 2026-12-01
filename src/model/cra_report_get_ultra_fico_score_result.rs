use serde::{Serialize, Deserialize};
use super::CraReportGetUltraFicoScore;
///The result of one UltraFICO scoring request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetUltraFicoScoreResult {
    ///Why the UltraFICO score could not be computed. `null` when a score was produced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    ///FICO exclusion code indicating why the score could not be computed from the consumer's data. `null` when unset and `"0"` when a score was produced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion_code: Option<String>,
    ///The FICO-provided identifier for the scoring request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico_scoring_request_id: Option<String>,
    ///The client-generated identifier supplied with the scoring request. `null` if none was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_correlation_id: Option<String>,
    ///A calculated UltraFICO score. `null` when the individual scoring request did not produce a score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultrafico_score: Option<CraReportGetUltraFicoScore>,
}
impl std::fmt::Display for CraReportGetUltraFicoScoreResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
