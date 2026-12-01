use serde::{Serialize, Deserialize};
use super::MonthlyAverage;
///Represents an amount and a monthly average
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AmountWithCurrencyWithMonthlyAverage {
    /**If the parent object represents a category of transactions, such as `total_amount`, `transfers_in`, `total_income`, etc. the `amount` represents the sum of all of the transactions in the group.

If the parent object is `cash_flow`, the `amount` represents the total value of all the inflows minus all the outflows across all the accounts in the report in the given time window.

If the parent object is `minimum_balance`, the `amount` represents the lowest balance of the account during the given time window.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The monthly average amount calculated by dividing the total by the number of calendar months in the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_average: Option<MonthlyAverage>,
    /**The unofficial currency code associated with the amount. Always `null` if `iso_currency_code` is non-`null`.

See the [currency code schema](https://plaid.com/docs/api/accounts#currency-code-schema) for a full listing of supported `unofficial_currency_code`s.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for AmountWithCurrencyWithMonthlyAverage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
