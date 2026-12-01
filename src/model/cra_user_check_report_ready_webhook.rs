use serde::{Serialize, Deserialize};
use super::{Products, WebhookEnvironmentValues};
///Fired when the Check Report is ready to be retrieved. The report expires 24 hours after it was created.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraUserCheckReportReadyWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///Specifies a list of products that have failed to generate for the report. Additional detail on what caused the failure can be found by calling the product /get endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_products: Option<Vec<Products>>,
    ///A list of `item_ids` included in the Check Report. Access to this field is in closed beta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_ids: Option<Vec<String>>,
    ///Specifies a list of products that have successfully been generated for the report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_products: Option<Vec<Products>>,
    ///The `user_id` associated with the user whose data is being requested. This is received by calling `/user/create`.
    pub user_id: String,
    ///`USER_CHECK_REPORT_READY`
    pub webhook_code: String,
    ///`CHECK_REPORT`
    pub webhook_type: String,
}
impl std::fmt::Display for CraUserCheckReportReadyWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
