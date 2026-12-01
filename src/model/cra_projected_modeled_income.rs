use serde::{Serialize, Deserialize};
use super::{CraAnnualIncomeValues, CraMonthlyIncomeValues};
///Forward-looking modeled estimate of income based on recent income transactions and trends in active streams.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraProjectedModeledIncome {
    ///Modeled estimate of the annual income.
    pub annual: CraAnnualIncomeValues,
    ///Modeled estimate of the monthly income.
    pub monthly: CraMonthlyIncomeValues,
}
impl std::fmt::Display for CraProjectedModeledIncome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
