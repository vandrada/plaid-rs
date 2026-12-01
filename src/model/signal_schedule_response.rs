use serde::{Serialize, Deserialize};
use super::{SignalScheduleRecommendation, SignalWarning};
///SignalScheduleResponse defines the response schema for `/signal/schedule`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SignalScheduleResponse {
    /**The recommended optimal date to submit the debit entry, formatted in ISO 8601 "YYYY-MM-DD" (e.g., "2024-03-30"). The `optimal_date` is derived from the date with rank = 1 in the following recommendations array.

NOTE: The `default_payment_method` field specified in the request will affect the recommendation, since we're accounting for debit settlement time.

The debit scheduling evaluation covers the banking days within the seven calendar days after the /signal/schedule request is submitted; the day of the request is never recommended. If no date within this period is considered likely to result in a successful debit attempt, `null` will be returned for the `optimal_date`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optimal_date: Option<chrono::NaiveDate>,
    ///This array provides a date-by-date evaluation of debit submission recommendations within the evaluation period. Each object in the array represents a retry recommendation for a specific date.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recommendations: Vec<SignalScheduleRecommendation>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///If bank information was not available to be used in the Signal Transaction Scores model, this array contains warnings describing why bank data is missing. If you want to receive an API error instead of scores in the case of missing bank data, file a support ticket or contact your Plaid account manager.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<SignalWarning>,
}
impl std::fmt::Display for SignalScheduleResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
