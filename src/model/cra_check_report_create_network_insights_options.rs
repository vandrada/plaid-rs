use serde::{Serialize, Deserialize};
use super::NetworkInsightsVersion;
///Defines configuration options to generate Network Insights
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportCreateNetworkInsightsOptions {
    ///The version of Network Insights. Required if using Network Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_insights_version: Option<NetworkInsightsVersion>,
}
impl std::fmt::Display for CraCheckReportCreateNetworkInsightsOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
