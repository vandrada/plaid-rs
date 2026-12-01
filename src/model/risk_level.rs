use serde::{Serialize, Deserialize};
///Risk level for the given risk check type.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RiskLevel {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}
