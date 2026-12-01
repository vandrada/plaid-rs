use serde::{Serialize, Deserialize};
use super::{
    CraPartnerInsightsFicoReportCharacteristics, CraPartnerInsightsUltraFicoScoreResult,
};
///The calculated UltraFICO® scores returned as part of the Partner Insights report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraPartnerInsightsFicoResults {
    ///Client-generated identifier that uniquely identifies the FICO Application across FICO systems.
    pub lender_application_id: String,
    ///Report characteristics returned by FICO describing the banking data used to generate the UltraFICO® score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_characteristics: Option<CraPartnerInsightsFicoReportCharacteristics>,
    ///UltraFICO® scoring results, one per provided UltraFICO scoring request.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ultrafico_score_results: Vec<CraPartnerInsightsUltraFicoScoreResult>,
}
impl std::fmt::Display for CraPartnerInsightsFicoResults {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
