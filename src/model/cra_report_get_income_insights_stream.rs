use serde::{Serialize, Deserialize};
use super::{CraIncomeMetrics, CraIncomeStreamInsights, CraIncomeTransaction};
///An income stream detected for the user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetIncomeInsightsStream {
    ///The most common name or original description for the underlying income transactions. Only populated when `scope` is `CLIENT_USER`; `null` for any other scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    ///Maximum of all dates within the specific income stream. The date will be returned in an ISO 8601 format (YYYY-MM-DD). May be `null` if the producer could not compute a date range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<chrono::NaiveDate>,
    ///Modeled income metrics for a given income stream or user summary.
    pub income_metrics: CraIncomeMetrics,
    ///A unique identifier for an income stream. If the report is regenerated and a new `report_id` is created, the new report will have a new set of `income_stream_id`s.
    pub income_stream_id: String,
    ///Modeled insights for a given income stream.
    pub insights: CraIncomeStreamInsights,
    ///Minimum of all dates within the specific income stream. The date will be returned in an ISO 8601 format (YYYY-MM-DD). May be `null` if the producer could not compute a date range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<chrono::NaiveDate>,
    ///The transactions data for the income stream ordered by ascending date. Only populated when `scope` is `CLIENT_USER`; empty for any other scope.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<CraIncomeTransaction>,
}
impl std::fmt::Display for CraReportGetIncomeInsightsStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
