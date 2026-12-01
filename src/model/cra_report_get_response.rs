use serde::{Serialize, Deserialize};
use super::{CheckReportWarning, CraReportGetReport};
///CraReportGetResponse defines the response schema for `/cra/report/get`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetResponse {
    ///The unique ID representing the end user that you supplied as `client_user_id` when creating the user via `/user/create`. `null` if the user has no `client_user_id` on record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_user_id: Option<String>,
    ///The Consumer Report returned by `/cra/report/get`.
    pub report: CraReportGetReport,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    pub user_id: String,
    ///User or report-level errors that affected the overall report but do not map to a specific product failure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<CheckReportWarning>,
}
impl std::fmt::Display for CraReportGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
