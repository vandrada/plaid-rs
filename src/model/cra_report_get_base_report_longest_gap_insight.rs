use serde::{Serialize, Deserialize};
///The largest number of days between sequential transactions in one calendar month.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportLongestGapInsight {
    ///The largest number of days between sequential transactions in the month. `null` if the month has fewer than two transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,
    ///The end date of the month, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    pub end_date: chrono::NaiveDate,
    ///The start date of the month, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    pub start_date: chrono::NaiveDate,
}
impl std::fmt::Display for CraReportGetBaseReportLongestGapInsight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
