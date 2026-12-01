use serde::{Serialize, Deserialize};
use super::{CategoryExpenses, MonthlyAverage, MonthlySummary};
///Insights into loan disbursement transactions received by the user, tracking incoming funds from loan providers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LoanDisbursementsIndicators {
    ///The total value of inflow transactions categorized as `LOAN_DISBURSEMENTS`, across all the accounts in the report within the requested time window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///Detailed categories view of all the transactions that fall into the `LOAN_DISBURSEMENTS` credit category within the given time window, across all the accounts in the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub category_details: Vec<CategoryExpenses>,
    ///The number of days since the last transaction that falls into the `LOAN_DISBURSEMENTS` credit category, across all the accounts in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_last_occurrence: Option<i64>,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The monthly average amount calculated by dividing the total by the number of calendar months in the time period.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monthly_average: Option<MonthlyAverage>,
    ///The monthly summaries of the transactions that fall into the `LOAN_DISBURSEMENTS` category within the given time window, across all the accounts in the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub monthly_summaries: Vec<MonthlySummary>,
    /**The percentage of the user's monthly inflows that was received on transactions that fall into the `LOAN_DISBURSEMENTS` credit category within the given time window, across all the accounts in the report. For example, a value of 100 indicates that 100% of the inflows were spent on transactions that fall into the `LOAN_DISBURSEMENTS` credit category.
If there's no available income for the given time period, this field value will be `-1`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percentage_of_income: Option<f64>,
    /**Up to 3 top service providers that the user had the most transactions for in the given time window, in descending order of total spend.

If the user has not received money from any provider in the given time window, this list will be empty.*/
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub top_providers: Vec<String>,
    ///The total number of transactions that fall into the `LOAN_DISBURSEMENTS` credit category, across all the accounts in the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions_count: Option<i64>,
    /**The unofficial currency code associated with the amount. Always `null` if `iso_currency_code` is non-`null`.

See the [currency code schema](https://plaid.com/docs/api/accounts#currency-code-schema) for a full listing of supported `unofficial_currency_code`s.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for LoanDisbursementsIndicators {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
