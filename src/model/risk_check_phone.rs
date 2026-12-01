use serde::{Serialize, Deserialize};
use super::{RiskCheckLinkedService, RiskLevel};
///Result summary object specifying values for `phone` attributes of risk check.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskCheckPhone {
    ///List of factors, when available, that contribute towards the risk level of the given risk check type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub factors: Option<Vec<String>>,
    ///A list of online services where this phone number has been detected to have accounts or other activity.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub linked_services: Vec<RiskCheckLinkedService>,
    ///Risk level for the given risk check type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<RiskLevel>,
}
impl std::fmt::Display for RiskCheckPhone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
