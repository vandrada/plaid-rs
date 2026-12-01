use serde::{Serialize, Deserialize};
///The version of Network Insights. Required if using Network Insights.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum NetworkInsightsVersion {
    #[serde(rename = "NI1")]
    Ni1,
}
