use serde::{Serialize, Deserialize};
///Type of home lending report.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCheckReportVerificationGetReportType {
    #[serde(rename = "VOA")]
    Voa,
    #[serde(rename = "EMPLOYMENT_REFRESH")]
    EmploymentRefresh,
    #[serde(rename = "INCOME")]
    Income,
}
