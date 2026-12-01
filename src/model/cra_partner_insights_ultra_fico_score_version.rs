use serde::{Serialize, Deserialize};
///The version of the UltraFICO® score.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraPartnerInsightsUltraFicoScoreVersion {
    #[serde(rename = "1.0")]
    CraPartnerInsightsUltraFicoScoreVersion10,
}
