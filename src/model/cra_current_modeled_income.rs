use serde::{Serialize, Deserialize};
use super::{CraAnnualIncomeValues, CraMonthlyIncomeValues};
///Modeled estimate of current income based on recently observed income transactions.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCurrentModeledIncome {
    ///Modeled estimate of the annual income.
    pub annual: CraAnnualIncomeValues,
    ///Modeled estimate of the monthly income.
    pub monthly: CraMonthlyIncomeValues,
}
impl std::fmt::Display for CraCurrentModeledIncome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
