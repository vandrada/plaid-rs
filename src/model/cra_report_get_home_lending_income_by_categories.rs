use serde::{Serialize, Deserialize};
use super::CraReportGetHomeLendingCategoryIncome;
///Modeled income for one currency, broken down by income category.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingIncomeByCategories {
    ///The income categories observed for this currency, ordered by primary and then secondary category.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<CraReportGetHomeLendingCategoryIncome>,
    ///The ISO 4217 currency code of the amount or balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    /**The unofficial currency code associated with the amount or balance. Always `null` if `iso_currency_code` is non-null.
Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CraReportGetHomeLendingIncomeByCategories {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
