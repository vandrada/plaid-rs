use serde::{Serialize, Deserialize};
use super::CraVerificationIncomeValues;
///Modeled estimate of current income based on recently observed income transactions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationModeledIncome {
    ///Modeled income values for a given time period.
    pub annual: CraVerificationIncomeValues,
    ///Modeled income values for a given time period.
    pub monthly: CraVerificationIncomeValues,
}
impl std::fmt::Display for CraVerificationModeledIncome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
