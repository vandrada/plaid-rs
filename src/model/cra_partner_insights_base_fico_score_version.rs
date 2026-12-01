use serde::{Serialize, Deserialize};
///The version of the base FICO score model.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraPartnerInsightsBaseFicoScoreVersion {
    #[serde(rename = "8")]
    CraPartnerInsightsBaseFicoScoreVersion8,
    #[serde(rename = "9")]
    CraPartnerInsightsBaseFicoScoreVersion9,
    #[serde(rename = "10")]
    CraPartnerInsightsBaseFicoScoreVersion10,
    #[serde(rename = "10T")]
    CraPartnerInsightsBaseFicoScoreVersion10T,
}
