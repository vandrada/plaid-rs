use serde::{Serialize, Deserialize};
use super::{CraReportErrorCode, CraReportScope, CreditProduct, WebhookEnvironmentValues};
///Fired when generation finishes for a Consumer Report requested via `/cra/report/create` or a Link session configured with `cra_report_parameter`, whether every requested product was generated, only some were, or none were. `successful_products` and `failed_products` indicate which products were generated, and `error_code` is populated when every product failed. Call `/cra/report/get` for the generated products and for error details on failed products.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportReadyWebhook {
    ///The `client_report_id` you supplied when requesting the report, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_report_id: Option<String>,
    ///The `client_user_id` you supplied for this user when calling `/user/create`. `null` if no `client_user_id` is associated with the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_user_id: Option<String>,
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    /**The reason every product in a Consumer Report failed to generate. `null` when at least one product succeeded.

`DATA_UNAVAILABLE`: Plaid could not retrieve enough data from the user's Items to generate any of the requested products. Sending the user through Link to add or repair Items may resolve this.

`INTERNAL_SERVER_ERROR`: Plaid encountered an unexpected error while generating the report.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<CraReportErrorCode>,
    ///Specifies a list of products that have failed to generate for the report. Additional detail on what caused the failure can be found in the product's `errors` when calling `/cra/report/get`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_products: Vec<CreditProduct>,
    ///The timestamp when the products were generated, in ISO 8601 format. Null if there are no successful products.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated_time: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub report_id: Option<serde_json::Value>,
    ///Determines whose items are used. `PLAID_NETWORK` (default) uses the Plaid Network view of the user's profile. `CLIENT_USER` uses only the items linked by this client.
    pub scope: CraReportScope,
    ///Specifies a list of products that have successfully been generated for the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub successful_products: Vec<CreditProduct>,
    ///The `user_id` associated with the user whose data is being requested. This is received by calling `/user/create`.
    pub user_id: String,
    ///`CRA_REPORT_READY`
    pub webhook_code: String,
    ///`CRA_REPORT`
    pub webhook_type: String,
}
impl std::fmt::Display for CraReportReadyWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
