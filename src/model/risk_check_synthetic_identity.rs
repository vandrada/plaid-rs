use serde::{Serialize, Deserialize};
use super::{RiskLevel, SyntheticFraud};
/**Field containing the data used in determining the outcome of the synthetic identity risk check.

Contains the following fields:

`score` - A score from 0 to 100 indicating the likelihood that the user is a synthetic identity.*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskCheckSyntheticIdentity {
    ///Field containing the data used in determining the outcome of a synthetic fraud risk check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_party_synthetic_fraud: Option<SyntheticFraud>,
    ///Risk level for the given risk check type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<RiskLevel>,
    ///A score from 0 to 100 indicating the likelihood that the user is a synthetic identity.
    pub score: i64,
    ///Field containing the data used in determining the outcome of a synthetic fraud risk check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub third_party_synthetic_fraud: Option<SyntheticFraud>,
}
impl std::fmt::Display for RiskCheckSyntheticIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
