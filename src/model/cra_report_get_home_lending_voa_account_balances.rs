use serde::{Serialize, Deserialize};
///Balance data for an account in a Home Lending VOA report. Omitted in the Employment Refresh format.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingVoaAccountBalances {
    ///The amount of funds available to be withdrawn from the account, as determined by the financial institution. `null` if the institution does not provide an `available` balance. If `current` is `null`, this field is guaranteed not to be `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<f64>,
    ///The total amount of funds in or owed by the account. If `available` is `null`, this field is guaranteed not to be `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<f64>,
    ///The ISO 4217 currency code of the amount or balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The average historical balance over the most recent 60 days. `null` if it could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_recent_sixty_day_average_balance: Option<f64>,
    ///The average historical balance over the most recent 30 days. `null` if it could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_recent_thirty_day_average_balance: Option<f64>,
    /**The unofficial currency code associated with the amount or balance. Always `null` if `iso_currency_code` is non-null.
Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CraReportGetHomeLendingVoaAccountBalances {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
