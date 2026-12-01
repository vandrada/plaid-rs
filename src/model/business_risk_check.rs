use serde::{Serialize, Deserialize};
use super::BusinessVerificationStatusRiskCheck;
///Results from the business risk assessment check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessRiskCheck {
    ///A score from 0 to 100 indicating the risk assessment for the business. `null` if no risk score is available for this verification. Industry classification may still be available when the risk score is `null`. A completed check can have `status: failed` and a `null` score when the risk assessment could not be completed; this does not represent a score of zero or a high-risk assessment. Read `status` separately to determine the check outcome; `null` does not mean the check is still running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
    ///Status of the business risk assessment check
    pub status: BusinessVerificationStatusRiskCheck,
}
impl std::fmt::Display for BusinessRiskCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
