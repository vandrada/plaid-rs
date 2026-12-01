use serde::{Serialize, Deserialize};
use super::{AmountWithCurrency, NegativeBalanceOccurrence};
///Insights into negative balance occurrences, including frequency, duration, and minimum balance details.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NegativeBalanceInsights {
    /**The number of days since the last transaction that caused any account in the report to have a negative balance.

This value is inclusive of the date of the last negative balance, meaning that if the last negative balance occurred today, this value will be `0`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_since_last_occurrence: Option<i64>,
    ///The number of aggregated days that the accounts in the report has had a negative balance within the given time window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_with_negative_balance: Option<i64>,
    ///A monetary amount with its associated currency information, supporting both official and unofficial currency codes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_balance: Option<AmountWithCurrency>,
    /**The summary of the negative balance occurrences for this account.

If the user has not had a negative balance in the account in the given time window, this list will be empty.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrences: Option<Vec<NegativeBalanceOccurrence>>,
}
impl std::fmt::Display for NegativeBalanceInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
