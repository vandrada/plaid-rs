use serde::{Serialize, Deserialize};
use super::RiskLevel;
///Result summary object specifying values for network attributes of risk check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskCheckNetwork {
    ///List of factors, when available, that contribute towards the risk level of the given risk check type.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub factors: Vec<String>,
    ///Risk level for the given risk check type.
    pub risk_level: RiskLevel,
}
impl std::fmt::Display for RiskCheckNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
