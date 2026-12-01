use serde::{Serialize, Deserialize};
/**How Plaid should deliver the Plaid Link session to the customer. Only available to customers enabled for Link Delivery (beta). To request Link Delivery access, contact your account manager.

`sms` will deliver via SMS. Must pass `user.phone_number`.

`email` will deliver via email. Must pass `user.email_address`.

Link Delivery is only available in Production.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum HostedLinkDeliveryMethod {
    #[serde(rename = "sms")]
    Sms,
    #[serde(rename = "email")]
    Email,
}
