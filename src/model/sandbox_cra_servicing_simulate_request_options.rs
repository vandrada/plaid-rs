use serde::{Serialize, Deserialize};
use super::SandboxCraServicingSimulateErrorWebhookCode;
///Optional parameters controlling the simulated report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxCraServicingSimulateRequestOptions {
    ///If set, skip report generation and instead fire a `CRA_REPORT_UPDATED` error webhook carrying this code. The accepted values depend on the `scope` of the subscription being simulated, since a simulation can only fire a webhook that scope would send in Production. A `CLIENT_USER` subscription accepts `USER_NOT_FOUND` and `PRODUCT_GENERATION_FAILED`; a `PLAID_NETWORK` subscription accepts `UNMATCH`, `DATA_UNAVAILABLE`, `NO_ELIGIBLE_ITEMS_ON_PROFILE`, and `PRODUCT_GENERATION_FAILED`. Supplying a code that does not match the subscription's scope returns an `INVALID_FIELD` error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_webhook_code: Option<SandboxCraServicingSimulateErrorWebhookCode>,
    ///The end of the synthesized transaction window ("the present"), as a YYYY-MM-DD date. Accepts past or future dates up to 180 days ahead; defaults to today. A later value appends newer transactions without churning earlier ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transactions_end_date: Option<chrono::NaiveDate>,
}
impl std::fmt::Display for SandboxCraServicingSimulateRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
