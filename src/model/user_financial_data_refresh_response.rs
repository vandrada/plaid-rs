use serde::{Serialize, Deserialize};
use super::RefreshResult;
///UserFinancialDataRefreshResponse defines the response schema for `/user/financial_data/refresh`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserFinancialDataRefreshResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<RefreshResult>>,
    ///The user ID associated with the refresh request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
impl std::fmt::Display for UserFinancialDataRefreshResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
