use serde::{Serialize, Deserialize};
///The monthly average amount calculated by dividing the total by the number of calendar months in the time period.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MonthlyAverage {
    /**The monthly average amount of all the aggregated transactions of the given category, across all the accounts for the given time window.

The average is calculated by dividing the total amount of the transactions by the number of calendar months in the given time window.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    /**The unofficial currency code associated with the amount. Always `null` if `iso_currency_code` is non-`null`.

See the [currency code schema](https://plaid.com/docs/api/accounts#currency-code-schema) for a full listing of supported `unofficial_currency_code`s.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for MonthlyAverage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
