use serde::{Serialize, Deserialize};
use super::CraUltraFicoScoreVersion;
///A calculated UltraFICO score. `null` when the individual scoring request did not produce a score.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetUltraFicoScore {
    ///Whether inquiries adversely affected the score but were not represented in the reason codes. Sometimes referred to as the FACTA Flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub did_inquiries_adversely_affect_score: Option<bool>,
    ///Reasons the score moved downward, in priority order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub negative_reason_codes: Vec<String>,
    ///Reasons the score moved upward, in priority order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub positive_reason_codes: Vec<String>,
    ///The numeric UltraFICO score.
    pub score: i64,
    ///The version of the UltraFICO score.
    pub ultrafico_score_version: CraUltraFicoScoreVersion,
}
impl std::fmt::Display for CraReportGetUltraFicoScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
