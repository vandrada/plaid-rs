use serde::{Serialize, Deserialize};
use super::RecommendationString;
///Conveys information on if a retry is recommended on a given date
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalScheduleRecommendation {
    ///The specific date for submitting the debit entry, formatted in ISO 8601 (e.g., "2025-01-17").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<chrono::NaiveDate>,
    ///The rank of the recommendation based on the likelihood of debit success, with 1 representing the most optimal date. Dates with `NOT_RECOMMENDED` or `UNKNOWN` will have rank `null`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<i64>,
    ///The recommendation result for that date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recommendation: Option<RecommendationString>,
}
impl std::fmt::Display for SignalScheduleRecommendation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
