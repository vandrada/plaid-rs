use serde::{Serialize, Deserialize};
use super::LiabilityOverrideAprType;
///An APR that applies to a line of credit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityOverrideApr {
    ///The Annual Percentage Rate applied, between 0 and 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apr_percentage: Option<f64>,
    ///The type of balance to which the APR applies.
    pub apr_type: LiabilityOverrideAprType,
    ///Amount of money that is subjected to the APR if a balance was carried beyond payment due date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance_subject_to_apr: Option<f64>,
    ///Amount of money charged due to interest from last statement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_charge_amount: Option<f64>,
}
impl std::fmt::Display for LiabilityOverrideApr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
