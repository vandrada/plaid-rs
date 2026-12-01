use serde::{Serialize, Deserialize};
///Modeled estimate of the monthly income.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraMonthlyIncomeValues {
    ///Gross Income modeled from trends of observed transactions.
    pub gross_income: f64,
    ///Net Income estimated from observed transactions.
    pub net_income: f64,
}
impl std::fmt::Display for CraMonthlyIncomeValues {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
