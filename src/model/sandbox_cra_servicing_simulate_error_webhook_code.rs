use serde::{Serialize, Deserialize};
///If set, skip report generation and instead fire a `CRA_REPORT_UPDATED` error webhook carrying this code. The accepted values depend on the `scope` of the subscription being simulated, since a simulation can only fire a webhook that scope would send in Production. A `CLIENT_USER` subscription accepts `USER_NOT_FOUND` and `PRODUCT_GENERATION_FAILED`; a `PLAID_NETWORK` subscription accepts `UNMATCH`, `DATA_UNAVAILABLE`, `NO_ELIGIBLE_ITEMS_ON_PROFILE`, and `PRODUCT_GENERATION_FAILED`. Supplying a code that does not match the subscription's scope returns an `INVALID_FIELD` error.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum SandboxCraServicingSimulateErrorWebhookCode {
    #[serde(rename = "USER_NOT_FOUND")]
    UserNotFound,
    #[serde(rename = "PRODUCT_GENERATION_FAILED")]
    ProductGenerationFailed,
    #[serde(rename = "UNMATCH")]
    Unmatch,
    #[serde(rename = "DATA_UNAVAILABLE")]
    DataUnavailable,
    #[serde(rename = "NO_ELIGIBLE_ITEMS_ON_PROFILE")]
    NoEligibleItemsOnProfile,
}
