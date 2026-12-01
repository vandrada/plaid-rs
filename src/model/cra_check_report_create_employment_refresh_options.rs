use serde::{Serialize, Deserialize};
///Defines configuration options for the Employment Refresh Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportCreateEmploymentRefreshOptions {
    ///The number of days of data to request for the report. This field is required if an Employment Refresh Report is requested. Maximum is 731.
    pub days_requested: i64,
}
impl std::fmt::Display for CraCheckReportCreateEmploymentRefreshOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
