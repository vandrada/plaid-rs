use serde::{Serialize, Deserialize};
/**The current delivery status of the webhook.

`PENDING`: Plaid hasn't recorded a successful delivery and may retry. The webhook may have been delivered even if its status is `PENDING`.

`DELIVERED`: Your endpoint returned a 2xx response.

`FAILED`: Plaid stopped retrying without receiving a 2xx response.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum WebhookEventDeliveryStatus {
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "DELIVERED")]
    Delivered,
    #[serde(rename = "FAILED")]
    Failed,
}
