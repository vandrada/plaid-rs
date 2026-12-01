use serde::{Serialize, Deserialize};
use super::{
    AmountWithCurrencyWithMonthlyAverage, ExpenditureSummary, OutlierTransactionsInsights,
};
///Comprehensive analysis of spending patterns, categorizing expenses into essential, non-essential, and other categories.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExpenditureInsights {
    ///Net cash flow for the period (inflows minus outflows), including a monthly average.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_flow: Option<AmountWithCurrencyWithMonthlyAverage>,
    ///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub essential_expenditure: Option<ExpenditureSummary>,
    ///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub non_essential_expenditure: Option<ExpenditureSummary>,
    ///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_expenditure: Option<ExpenditureSummary>,
    ///Insights into unusually large transactions that exceed typical spending patterns for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outlier_transactions: Option<OutlierTransactionsInsights>,
    ///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_expenditure: Option<ExpenditureSummary>,
    ///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfers_out: Option<ExpenditureSummary>,
}
impl std::fmt::Display for ExpenditureInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
