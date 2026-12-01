use serde::{Serialize, Deserialize};
///The ending balance of the month. This will be the same as the starting balance of the next month. This field will not be available for the last monthly summary.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowReportMonthlySummaryEndingBalance {
    ///Value of amount with up to 2 decimal places.
    pub amount: f64,
    ///The ISO-4217 currency code of the amount. Always `null` if `unofficial_currency_code` is non-`null`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The unofficial currency code of the amount. Always `null` if `iso_currency_code` is non-`null`. Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CashflowReportMonthlySummaryEndingBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
