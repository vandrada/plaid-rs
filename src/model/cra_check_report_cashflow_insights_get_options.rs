use serde::{Serialize, Deserialize};
use super::CashflowAttributesVersion;
///Deprecated. This field is no longer accepted for new clients (created on or after 2026-07-01). New clients should specify required products when creating the Consumer Report. Existing integrations may continue to pass `options`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportCashflowInsightsGetOptions {
    ///The version of cashflow attributes. Required if using Cash Flow Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes_version: Option<CashflowAttributesVersion>,
}
impl std::fmt::Display for CraCheckReportCashflowInsightsGetOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
