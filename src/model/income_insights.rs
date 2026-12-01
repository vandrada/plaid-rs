use serde::{Serialize, Deserialize};
use super::AmountWithCurrencyWithMonthlyAverage;
///Comprehensive income analysis including total income, income excluding transfers, and inbound transfer amounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IncomeInsights {
    ///Income excluding account transfer transactions for the period, including a monthly average.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_excluding_transfers: Option<AmountWithCurrencyWithMonthlyAverage>,
    ///The total amount of all income transactions in the given time period, including a monthly average.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_income: Option<AmountWithCurrencyWithMonthlyAverage>,
    ///Sum of inbound transfer transactions for the period, including a monthly average.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfers_in: Option<AmountWithCurrencyWithMonthlyAverage>,
}
impl std::fmt::Display for IncomeInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
