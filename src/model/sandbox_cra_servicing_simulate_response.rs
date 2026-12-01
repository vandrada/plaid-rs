use serde::{Serialize, Deserialize};
///SandboxCraServicingSimulateResponse defines the response schema for `/sandbox/cra/servicing/simulate`
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SandboxCraServicingSimulateResponse {
    ///The `cra-report` token for the seeded snapshot. Pin as `report_id` on `/cra/check_report/base_report/get` or `/cra/check_report/income_insights/get`. Omitted when `error_webhook_code` was used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<String>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for SandboxCraServicingSimulateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
