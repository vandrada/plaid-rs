use serde::{Serialize, Deserialize};
use super::{CraReportScope, CreditProduct, WebhookEnvironmentValues};
///Fired when a subscribed Consumer Report has been updated. Retrieve the updated products by calling the relevant product `/get` endpoint. A single webhook covers all Consumer Report update subscriptions; the `successful_products`/`failed_products` fields indicate which products were updated, and the `scope` field indicates the data the report was computed over.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportUpdatedWebhook {
    ///The `client_user_id` you supplied for this user when calling `/user/create`.
    pub client_user_id: String,
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///The reason all products failed to update. Populated only when every requested product failed; null if any product succeeded. For example, `PRODUCT_GENERATION_FAILED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    ///Specifies a list of products that have failed to update for the report. Additional detail on what caused the failure can be found by calling the product `/get` endpoint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_products: Vec<CreditProduct>,
    ///The timestamp when the products were generated, in ISO 8601 format. Null if there are no successful products.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The identifier of the Consumer Report that was updated. Pass this value to the relevant product `/get` endpoint to retrieve the updated report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<String>,
    ///Determines whose items are used. `PLAID_NETWORK` (default) uses the Plaid Network view of the user's profile. `CLIENT_USER` uses only the items linked by this client.
    pub scope: CraReportScope,
    ///Specifies a list of products that have successfully been updated for the report. Call the product `/get` endpoint to retrieve them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successful_products: Vec<CreditProduct>,
    ///The `user_id` associated with the user whose data is being requested. This is received by calling `/user/create`.
    pub user_id: String,
    ///`CRA_REPORT_UPDATED`
    pub webhook_code: String,
    ///`CRA_REPORT`
    pub webhook_type: String,
}
impl std::fmt::Display for CraReportUpdatedWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
