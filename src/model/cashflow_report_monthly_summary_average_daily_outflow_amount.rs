use serde::{Serialize, Deserialize};
///The average daily sum of outflow transactions, calculated over the month. Always represented as a positive monetary amount.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowReportMonthlySummaryAverageDailyOutflowAmount {
    ///Value of amount with up to 2 decimal places.
    pub amount: f64,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The unofficial currency code of the amount. Always `null` if `iso_currency_code` is non-`null`. Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CashflowReportMonthlySummaryAverageDailyOutflowAmount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
