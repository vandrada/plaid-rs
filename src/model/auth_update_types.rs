use serde::{Serialize, Deserialize};
///The possible types of auth data that may have changed.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AuthUpdateTypes {
    #[serde(rename = "account_number")]
    AccountNumber,
    #[serde(rename = "routing_number")]
    RoutingNumber,
    #[serde(rename = "account_number_mask")]
    AccountNumberMask,
}
