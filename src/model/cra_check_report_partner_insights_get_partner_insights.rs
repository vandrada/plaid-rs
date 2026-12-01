use serde::{Serialize, Deserialize};
use super::{CraPartnerInsightsFicoInput, PrismVersions};
///Deprecated. This field is no longer accepted for new clients (created on or after 2026-07-01). New clients should specify required products when creating the Consumer Report. Existing integrations may continue to pass `partner_insights`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportPartnerInsightsGetPartnerInsights {
    ///Configuration for the FICO products used in the Partner Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico: Option<CraPartnerInsightsFicoInput>,
    ///The versions of Prism products to evaluate
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prism_versions: Option<PrismVersions>,
}
impl std::fmt::Display for CraCheckReportPartnerInsightsGetPartnerInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
