use serde::{Serialize, Deserialize};
use super::NetworkInsightsVersion;
///Deprecated. This field is no longer accepted for new clients (created on or after 2026-07-01). New clients should specify required products when creating the Consumer Report. Existing integrations may continue to pass `options`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportNetworkInsightsGetOptions {
    ///The version of Network Insights. Required if using Network Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_insights_version: Option<NetworkInsightsVersion>,
}
impl std::fmt::Display for CraCheckReportNetworkInsightsGetOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
