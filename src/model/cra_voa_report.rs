use serde::{Serialize, Deserialize};
use super::{CraVoaReportAttributes, CraVoaReportItem};
///An object representing a VOA report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVoaReport {
    ///Attributes for the VOA report.
    pub attributes: CraVoaReportAttributes,
    ///The number of days of transaction history that the VOA report covers.
    pub days_requested: f64,
    ///The date and time when the VOA Report was created, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (e.g. "2018-04-12T03:32:11Z").
    pub generated_time: chrono::DateTime<chrono::Utc>,
    ///Data returned by Plaid about each of the Items included in the Base Report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<CraVoaReportItem>,
}
impl std::fmt::Display for CraVoaReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
