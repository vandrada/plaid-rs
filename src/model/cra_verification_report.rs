use serde::{Serialize, Deserialize};
use super::{CraEmploymentRefreshReport, CraVerificationIncomeReport, CraVoaReport};
///Contains data for the CRA Home Lending Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationReport {
    ///Client-generated identifier, which can be used by lenders to track loan applications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    ///An object representing an Employment Refresh Report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub employment_refresh: Option<CraEmploymentRefreshReport>,
    ///A unique token that can be shared with GSEs in order to provide them access to the report. This is automatically created during report generation when GSE options are specified.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gse_reference_id: Option<String>,
    ///An object representing an Income Report within the Home Lending Report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income: Option<CraVerificationIncomeReport>,
    ///The unique identifier associated with the Home Lending Report object. This ID will be the same as the Base Report ID.
    pub report_id: String,
    ///An object representing a VOA report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voa: Option<CraVoaReport>,
}
impl std::fmt::Display for CraVerificationReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
