use serde::{Serialize, Deserialize};
use super::{CheckReportRepairableItem, PlaidError, Products, WebhookEnvironmentValues};
///Fired when a Check Report has failed to generate. To get more details, call `/user/items/get` and check for non-null `error` objects on the associated Items in the response. These `error` objects will contain more details on why the Item is in an error state and how to resolve it. After resolving the errors, you can try to re-generate the report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraUserCheckReportFailedWebhook {
    ///The Plaid environment the webhook was sent from
    pub environment: WebhookEnvironmentValues,
    ///Details on why the Check Report failed and how to resolve it.
    pub error: PlaidError,
    ///Specifies a list of products that failed to generate for the report. Populated when generation was attempted and all requested products failed. Additional detail on what caused the failure can be found by calling the product /get endpoint.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed_products: Vec<Products>,
    ///A list of `item_ids` included in the Check Report. Access to this field is in closed beta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_ids: Option<Vec<String>>,
    ///A list of Items that the end user can repair via Link [update mode](https://plaid.com/docs/link/update-mode). Empty when no Item is user-repairable. After repairing these Items, call `/cra/check_report/create` to regenerate the report.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repairable_items: Vec<CheckReportRepairableItem>,
    ///The `user_id` associated with the user whose data is being requested. This is received by calling `/user/create`.
    pub user_id: String,
    ///`USER_CHECK_REPORT_FAILED`
    pub webhook_code: String,
    ///`CHECK_REPORT`
    pub webhook_type: String,
}
impl std::fmt::Display for CraUserCheckReportFailedWebhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
