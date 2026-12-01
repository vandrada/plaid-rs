use serde::{Serialize, Deserialize};
use super::{
    CraVerificationIncomeMetrics, CraVerificationIncomeStreamInsights,
    CraVerificationIncomeTransaction,
};
///An income stream detected for the user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraVerificationIncomeStream {
    ///The most common name or original description for the underlying income transactions.
    pub description: String,
    ///Maximum of all dates within the specific income stream for days requested by the client. The date will be returned in an ISO 8601 format (YYYY-MM-DD).
    pub end_date: chrono::NaiveDate,
    ///Modeled income metrics for a given income stream or user summary.
    pub income_metrics: CraVerificationIncomeMetrics,
    ///A unique identifier for an income stream. If the report is regenerated and a new `report_id` is created, the new report will have a new set of `income_stream_id`s.
    pub income_stream_id: String,
    ///Modeled insights for a given income stream.
    pub insights: CraVerificationIncomeStreamInsights,
    ///Minimum of all dates within the specific income stream for days requested by the client. The date will be returned in an ISO 8601 format (YYYY-MM-DD).
    pub start_date: chrono::NaiveDate,
    ///The transactions data for the income stream ordered by ascending date.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<CraVerificationIncomeTransaction>,
}
impl std::fmt::Display for CraVerificationIncomeStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
