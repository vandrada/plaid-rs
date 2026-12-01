use serde::{Serialize, Deserialize};
use super::{CashAdvanceIncomeCategory, CashAdvancePayFrequency};
///An income stream returned by `/beta/cash_advance/income_insights/v1/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashAdvanceIncomeStream {
    ///The category of an income stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<CashAdvanceIncomeCategory>,
    ///The ISO-4217 currency code of the income stream. Always `USD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///The pay cadence of an income stream. `DYNAMIC` means the income recurs, but not on a regular schedule. `null` if the pay frequency could not be determined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pay_frequency: Option<CashAdvancePayFrequency>,
    ///The name of the income provider, such as an employer or benefits agency. `null` if the provider could not be identified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_name: Option<String>,
}
impl std::fmt::Display for CashAdvanceIncomeStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
