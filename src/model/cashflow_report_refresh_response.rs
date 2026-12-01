use serde::{Serialize, Deserialize};
///CashflowReportRefreshResponse defines the response schema for `/cashflow_report/refresh`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowReportRefreshResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for CashflowReportRefreshResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
