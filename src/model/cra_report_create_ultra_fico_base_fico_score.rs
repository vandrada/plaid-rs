use serde::{Serialize, Deserialize};
use super::{CraUltraFicoBaseFicoScoreVersion, CraUltraFicoBureau};
///The base FICO score used for an UltraFICO scoring request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportCreateUltraFicoBaseFicoScore {
    ///The version of the base FICO score model.
    pub base_fico_score_version: CraUltraFicoBaseFicoScoreVersion,
    ///The credit bureau that provided the base FICO score.
    pub bureau: CraUltraFicoBureau,
    ///Whether inquiries adversely affected the score but were not represented in the reason codes. Sometimes referred to as the FACTA Flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub did_inquiries_adversely_affect_score: Option<bool>,
    ///The reason codes associated with the score, in priority order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reason_codes: Vec<String>,
    ///The numeric base FICO score.
    pub score: i64,
}
impl std::fmt::Display for CraReportCreateUltraFicoBaseFicoScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
