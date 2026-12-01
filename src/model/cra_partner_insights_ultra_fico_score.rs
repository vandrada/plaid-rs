use serde::{Serialize, Deserialize};
use super::CraPartnerInsightsUltraFicoScoreVersion;
///The calculated UltraFICO® score.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraPartnerInsightsUltraFicoScore {
    ///Whether inquiries adversely affected the score but were not represented in one of the four reason codes. Sometimes referred to as the FACTA Flag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub did_inquiries_adversely_affect_score: Option<bool>,
    ///Negative reason codes associated with the score (reasons the score moved downward), in priority order. May contain up to 4 items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub negative_reason_codes: Option<Vec<String>>,
    ///Deprecated. Use `positive_reason_codes` instead. The first positive reason code associated with the score.
    #[serde(rename = "positive_reason_code_1")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub positive_reason_code1: Option<String>,
    ///Deprecated. Use `positive_reason_codes` instead. The second positive reason code associated with the score.
    #[serde(rename = "positive_reason_code_2")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub positive_reason_code2: Option<String>,
    ///Deprecated. Use `positive_reason_codes` instead. The third positive reason code associated with the score.
    #[serde(rename = "positive_reason_code_3")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub positive_reason_code3: Option<String>,
    ///Deprecated. Use `positive_reason_codes` instead. The fourth positive reason code associated with the score.
    #[serde(rename = "positive_reason_code_4")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub positive_reason_code4: Option<String>,
    ///Positive reason codes associated with the score (reasons the score moved upward), in priority order. May contain up to 4 items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub positive_reason_codes: Option<Vec<String>>,
    ///Deprecated. Use `negative_reason_codes` instead. The first reason code associated with the score.
    #[serde(rename = "reason_code_1")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code1: Option<String>,
    ///Deprecated. Use `negative_reason_codes` instead. The second reason code associated with the score.
    #[serde(rename = "reason_code_2")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code2: Option<String>,
    ///Deprecated. Use `negative_reason_codes` instead. The third reason code associated with the score.
    #[serde(rename = "reason_code_3")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code3: Option<String>,
    ///Deprecated. Use `negative_reason_codes` instead. The fourth reason code associated with the score.
    #[serde(rename = "reason_code_4")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code4: Option<String>,
    ///Numeric value of the UltraFICO® score.
    pub score: i64,
    ///The version of the UltraFICO® score.
    pub ultrafico_score_version: CraPartnerInsightsUltraFicoScoreVersion,
}
impl std::fmt::Display for CraPartnerInsightsUltraFicoScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
