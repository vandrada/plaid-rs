use serde::{Serialize, Deserialize};
use super::LoanInterestRateType;
///Information about the interest rate on a loan or line of credit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoanInterestRate {
    ///The interest rate percentage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percentage: Option<f64>,
    ///The type of interest rate.
    #[serde(rename = "type")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_: Option<LoanInterestRateType>,
}
impl std::fmt::Display for LoanInterestRate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
