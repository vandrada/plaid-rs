use serde::{Serialize, Deserialize};
use super::{CategoryExpenses, MonthlyAverage, MonthlySummary};
///Summary statistics for a specific expenditure category, including total amount, monthly average, and percentage of income.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExpenditureSummary {
    ///The total value of all the aggregated transactions in this expenditure category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The monthly average amount calculated by dividing the total by the number of calendar months in the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_average: Option<MonthlyAverage>,
    ///The monthly summaries of transactions in this expenditure group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub monthly_summaries: Vec<MonthlySummary>,
    /**The percentage of the total inflows that was spent in this expenses group, within the given time window across all the accounts in the report.
For example, a value of 100 represents that 100% of the inflows were spent on transactions that fall into this expenditure group.
If there's no available income for the given time period, this field value will be `-1`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percentage_of_income: Option<f64>,
    /**The primary credit categories of the expenses within the given time window, across all the accounts in the report.

The categories are sorted in descending order by the total value spent.
See the [category taxonomy](https://plaid.com/documents/credit-category-taxonomy.csv) for a full listing of category IDs.*/
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub top_categories: Vec<CategoryExpenses>,
    ///The total number of outflow transactions in this expenses group, within the given time window across all the accounts in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions_count: Option<i64>,
    /**The unofficial currency code associated with the amount. Always `null` if `iso_currency_code` is non-`null`.

See the [currency code schema](https://plaid.com/docs/api/accounts#currency-code-schema) for a full listing of supported `unofficial_currency_code`s.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for ExpenditureSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
