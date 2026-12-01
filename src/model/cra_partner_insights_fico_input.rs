use serde::{Serialize, Deserialize};
use super::CraPartnerInsightsUltraFicoScoreRequest;
///Configuration for the FICO products used in the Partner Insights product.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraPartnerInsightsFicoInput {
    ///ID provided by FICO that uniquely identifies the lender. Required for UltraFICO® score generation. Sometimes referred to as Lender Org ID.
    pub fico_lender_id: String,
    ///Client-generated identifier that uniquely identifies the FICO Application across FICO systems.
    pub lender_application_id: String,
    ///A list of UltraFICO® scoring requests. Each request contains all configuration required to generate an UltraFICO score.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ultrafico_score_requests: Vec<CraPartnerInsightsUltraFicoScoreRequest>,
}
impl std::fmt::Display for CraPartnerInsightsFicoInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
