use serde::{Serialize, Deserialize};
use super::RiskLevel;
///Field containing the data used in determining the outcome of a synthetic fraud risk check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntheticFraud {
    ///Risk level for the given risk check type.
    pub risk_level: RiskLevel,
}
impl std::fmt::Display for SyntheticFraud {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
