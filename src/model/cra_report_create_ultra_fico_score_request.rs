use serde::{Serialize, Deserialize};
use super::{CraReportCreateUltraFicoBaseFicoScore, CraUltraFicoScoreVersion};
///Configuration for one UltraFICO scoring request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportCreateUltraFicoScoreRequest {
    ///The base FICO score used for an UltraFICO scoring request.
    pub base_fico_score: CraReportCreateUltraFicoBaseFicoScore,
    ///FICO-provided identifier for a scoring request. Only provide this for a FICO-led flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico_scoring_request_id: Option<String>,
    ///Client-generated identifier used to correlate a scoring request with its result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_correlation_id: Option<String>,
    ///The version of the UltraFICO score.
    pub ultrafico_score_version: CraUltraFicoScoreVersion,
}
impl std::fmt::Display for CraReportCreateUltraFicoScoreRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
