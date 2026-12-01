use serde::{Serialize, Deserialize};
///Details about the total monthly income
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TotalMonthlyIncomeInsights {
    ///The aggregated income for the 30 days prior to subscription date
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_amount: Option<f64>,
    ///The sum of the historical average monthly income of each income source currently detected.
    pub current_amount: f64,
}
impl std::fmt::Display for TotalMonthlyIncomeInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
