use serde::{Serialize, Deserialize};
use super::LiabilityOverrideInterestRateType;
///Override the `interest_rate` field. Can only be set if `type` is `loan` or `line_of_credit`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityOverrideInterestRate {
    ///The interest rate percentage, between 0 and 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
    ///The type of interest rate.
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_: Option<LiabilityOverrideInterestRateType>,
}
impl std::fmt::Display for LiabilityOverrideInterestRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
