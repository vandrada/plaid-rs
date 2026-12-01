use serde::{Serialize, Deserialize};
use super::CashflowAttributesVersion;
///Defines configuration options to generate Cashflow Insights
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportCreateCashflowInsightsOptions {
    ///The version of cashflow attributes. Required if using Cash Flow Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes_version: Option<CashflowAttributesVersion>,
}
impl std::fmt::Display for CraCheckReportCreateCashflowInsightsOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
