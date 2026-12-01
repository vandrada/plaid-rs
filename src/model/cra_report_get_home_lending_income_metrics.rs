use serde::{Serialize, Deserialize};
use super::CraCurrentModeledIncome;
///Modeled current income for a given currency. Home Lending reports current income only; there is no projected income figure.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingIncomeMetrics {
    ///Modeled estimate of current income based on recently observed income transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<CraCurrentModeledIncome>,
    ///The ISO 4217 currency code of the amount or balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    /**The unofficial currency code associated with the amount or balance. Always `null` if `iso_currency_code` is non-null.
Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CraReportGetHomeLendingIncomeMetrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
