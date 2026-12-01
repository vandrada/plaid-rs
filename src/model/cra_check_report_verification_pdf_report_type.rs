use serde::{Serialize, Deserialize};
///The type of verification PDF report to fetch.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCheckReportVerificationPdfReportType {
    #[serde(rename = "voa")]
    Voa,
    #[serde(rename = "employment_refresh")]
    EmploymentRefresh,
    #[serde(rename = "income")]
    Income,
}
