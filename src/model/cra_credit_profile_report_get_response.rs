use serde::{Serialize, Deserialize};
use super::{CheckReportWarning, CraCreditProfileReport};
///CraCreditProfileReportGetResponse defines the response schema for `/cra/credit_profile/report/get`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCreditProfileReportGetResponse {
    ///Contains data for the CRA Credit Profile Report.
    pub report: CraCreditProfileReport,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    ///If the report generation was successful but a subset of data could not be retrieved, this array will contain information about the errors causing information to be missing
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<CheckReportWarning>,
}
impl std::fmt::Display for CraCreditProfileReportGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
