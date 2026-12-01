use serde::{Serialize, Deserialize};
use super::{CraPartnerInsightsBaseFicoScore, CraPartnerInsightsUltraFicoScoreVersion};
///Configuration required to generate a single UltraFICO® score.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraPartnerInsightsUltraFicoScoreRequest {
    ///Details about the base FICO score associated with an UltraFICO® scoring request.
    pub base_fico_score: CraPartnerInsightsBaseFicoScore,
    ///FICO identifier for a particular scoring request. Should only be provided by FICO as part of the FICO-led flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico_scoring_request_id: Option<String>,
    ///Client-generated identifier that can be used to correlate scoring requests with their scoring results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_correlation_id: Option<String>,
    ///The version of the UltraFICO® score.
    pub ultrafico_score_version: CraPartnerInsightsUltraFicoScoreVersion,
}
impl std::fmt::Display for CraPartnerInsightsUltraFicoScoreRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
