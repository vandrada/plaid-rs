use serde::{Serialize, Deserialize};
use super::CraPartnerInsightsUltraFicoScore;
///The result of a single UltraFICO® score generation request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraPartnerInsightsUltraFicoScoreResult {
    ///Human-readable description of why the UltraFICO® score could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_reason: Option<String>,
    ///FICO exclusion code indicating why an UltraFICO® score could not be computed due to consumer-data conditions (e.g. insufficient account history). `null` when the exclusion code is not set; "0" when a score was produced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exclusion_code: Option<String>,
    ///FICO-provided identifier that uniquely identifies this score generation request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico_scoring_request_id: Option<String>,
    ///Client-generated identifier that can be used to correlate scoring requests with their scoring results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_correlation_id: Option<String>,
    ///The calculated UltraFICO® score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultrafico_score: Option<CraPartnerInsightsUltraFicoScore>,
}
impl std::fmt::Display for CraPartnerInsightsUltraFicoScoreResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
