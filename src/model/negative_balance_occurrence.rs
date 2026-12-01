use serde::{Serialize, Deserialize};
use super::AmountWithCurrency;
///Details about a specific occurrence of a negative balance period, including start and end dates.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NegativeBalanceOccurrence {
    /**The date of the last transaction that caused the account to have a negative balance.
The date will be returned in an ISO 8601 format (YYYY-MM-DD).
This date is inclusive, meaning that this was the last date that the account had a negative balance.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    ///A monetary amount with its associated currency information, supporting both official and unofficial currency codes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_balance: Option<AmountWithCurrency>,
    /**The date of the first transaction that caused the account to have a negative balance.
The date will be returned in an ISO 8601 format (YYYY-MM-DD).*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for NegativeBalanceOccurrence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
