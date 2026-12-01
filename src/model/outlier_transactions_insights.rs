use serde::{Serialize, Deserialize};
use super::{AmountWithCurrency, CategoryExpenses};
///Insights into unusually large transactions that exceed typical spending patterns for the account.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OutlierTransactionsInsights {
    ///Up to 3 top categories of expenses in this group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub top_categories: Vec<CategoryExpenses>,
    ///A monetary amount with its associated currency information, supporting both official and unofficial currency codes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_amount: Option<AmountWithCurrency>,
    ///The total number of transactions whose value is above the threshold of normal amounts for a given account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions_count: Option<i64>,
}
impl std::fmt::Display for OutlierTransactionsInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
