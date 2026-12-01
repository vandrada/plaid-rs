use serde::{Serialize, Deserialize};
use super::{CraPartnerInsightsBaseFicoScoreVersion, CraPartnerInsightsBureau};
///Details about the base FICO score associated with an UltraFICO® scoring request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraPartnerInsightsBaseFicoScore {
    ///The version of the base FICO score model.
    pub base_fico_score_version: CraPartnerInsightsBaseFicoScoreVersion,
    ///The credit bureau that provided the base FICO score.
    pub bureau: CraPartnerInsightsBureau,
    ///Whether inquiries adversely affected the score but were not represented in one of the four reason codes. Sometimes referred to as the FACTA Flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub did_inquiries_adversely_affect_score: Option<bool>,
    ///Deprecated. Use `reason_codes` instead. The first reason code associated with the score.
    #[serde(rename = "reason_code_1")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code1: Option<String>,
    ///Deprecated. Use `reason_codes` instead. The second reason code associated with the score.
    #[serde(rename = "reason_code_2")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code2: Option<String>,
    ///Deprecated. Use `reason_codes` instead. The third reason code associated with the score.
    #[serde(rename = "reason_code_3")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code3: Option<String>,
    ///Deprecated. Use `reason_codes` instead. The fourth reason code associated with the score.
    #[serde(rename = "reason_code_4")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code4: Option<String>,
    ///Reason codes associated with the score, in priority order. May contain up to 4 items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_codes: Option<Vec<String>>,
    ///Numeric value of the base FICO score.
    pub score: i64,
}
impl std::fmt::Display for CraPartnerInsightsBaseFicoScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
