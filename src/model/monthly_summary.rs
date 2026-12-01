use serde::{Serialize, Deserialize};
use super::AmountWithCurrency;
///Monthly summary of transactions within a specific time period, showing aggregated amounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MonthlySummary {
    ///The end date of the month for the given report time window. Will be provided in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    ///The start date of the month for the given report time window. Will be provided in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
    ///A monetary amount with its associated currency information, supporting both official and unofficial currency codes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_amount: Option<AmountWithCurrency>,
}
impl std::fmt::Display for MonthlySummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
