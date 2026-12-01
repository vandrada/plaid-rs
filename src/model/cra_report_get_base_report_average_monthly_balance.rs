use serde::{Serialize, Deserialize};
use super::CreditAmountWithCurrency;
///The average balance of an account over one calendar month.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportAverageMonthlyBalance {
    ///This contains an amount, denominated in the currency specified by either `iso_currency_code` or `unofficial_currency_code`
    pub average_balance: CreditAmountWithCurrency,
    ///The end date of the month, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    pub end_date: chrono::NaiveDate,
    ///The start date of the month, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    pub start_date: chrono::NaiveDate,
}
impl std::fmt::Display for CraReportGetBaseReportAverageMonthlyBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
