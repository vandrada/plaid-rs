use serde::{Serialize, Deserialize};
///Risk level for the given risk check type, when available.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RiskLevelWithNoData {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "no_data")]
    NoData,
}
