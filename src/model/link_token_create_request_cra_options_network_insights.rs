use serde::{Serialize, Deserialize};
use super::NetworkInsightsVersion;
///Specifies options for initializing Link for use with the CRA Network Insights product.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTokenCreateRequestCraOptionsNetworkInsights {
    ///The version of Network Insights. Required if using Network Insights.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network_insights_version: Option<NetworkInsightsVersion>,
}
impl std::fmt::Display for LinkTokenCreateRequestCraOptionsNetworkInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
