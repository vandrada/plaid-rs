use serde::{Serialize, Deserialize};
use super::{CheckReportWarning, CraVerificationReport};
///CraCheckReportVerificationGetResponse defines the response schema for `/cra/check_report/verification/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraCheckReportVerificationGetResponse {
    ///Contains data for the CRA Home Lending Report.
    pub report: CraVerificationReport,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///If the home lending report generation was successful but a subset of data could not be retrieved, this array will contain information about the errors causing information to be missing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<CheckReportWarning>,
}
impl std::fmt::Display for CraCheckReportVerificationGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
