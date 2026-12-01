use serde::{Serialize, Deserialize};
use super::{CraPartnerInsightsFicoInput, PrismVersions};
///Defines configuration to generate Partner Insights.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportCreatePartnerInsightsOptions {
    ///Configuration for the FICO products used in the Partner Insights product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fico: Option<CraPartnerInsightsFicoInput>,
    ///The versions of Prism products to evaluate
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prism_versions: Option<PrismVersions>,
}
impl std::fmt::Display for CraCheckReportCreatePartnerInsightsOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
