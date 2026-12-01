use serde::{Serialize, Deserialize};
use super::{
    CraCheckReportCreateEmploymentRefreshOptions, CraCheckReportVerificationGetReportType,
};
///Options for configuring Home Lending Report (Verification Report) generation.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportHomeLendingReportOptions {
    ///Defines configuration options for the Employment Refresh Report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_refresh_options: Option<CraCheckReportCreateEmploymentRefreshOptions>,
    ///Specifies which types of home lending reports to generate.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reports_requested: Vec<CraCheckReportVerificationGetReportType>,
}
impl std::fmt::Display for CraCheckReportHomeLendingReportOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
