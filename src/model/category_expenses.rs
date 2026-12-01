use serde::{Serialize, Deserialize};
use super::MonthlyAverage;
///Detailed expense information for a specific credit category, including transaction count and total amount spent.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CategoryExpenses {
    ///The total value for all the transactions that fall into this category within the given time window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /**The ID of the credit category.

See the [category taxonomy](https://plaid.com/documents/credit-category-taxonomy.csv) for a full listing of category IDs.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The monthly average amount calculated by dividing the total by the number of calendar months in the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_average: Option<MonthlyAverage>,
    ///The total number of transactions that fall into this credit category within the given time window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions_count: Option<i64>,
    /**The unofficial currency code associated with the amount. Always `null` if `iso_currency_code` is non-`null`.

See the [currency code schema](https://plaid.com/docs/api/accounts#currency-code-schema) for a full listing of supported `unofficial_currency_code`s.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CategoryExpenses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
