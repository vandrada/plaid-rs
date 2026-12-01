use serde::{Serialize, Deserialize};
use super::CraEmploymentRefreshReportItem;
///An object representing an Employment Refresh Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraEmploymentRefreshReport {
    ///The number of days of transaction history that the Employment Refresh Report covers.
    pub days_requested: f64,
    ///The date and time when the Employment Refresh Report was created, in ISO 8601 format (e.g. "2018-04-12T03:32:11Z").
    pub generated_time: chrono::DateTime<chrono::Utc>,
    ///Data returned by Plaid about each of the Items included in the Employment Refresh Report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CraEmploymentRefreshReportItem>,
}
impl std::fmt::Display for CraEmploymentRefreshReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
