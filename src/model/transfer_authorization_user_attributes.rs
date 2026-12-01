use serde::{Serialize, Deserialize};
///Typed attributes of the end user that Plaid models directly in transfer authorization decisioning. Use `custom_attributes` for any other risk-relevant context.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferAuthorizationUserAttributes {
    ///The date and time the end user created their account on your platform, in ISO 8601 format (`YYYY-MM-DDTHH:mm:ssZ`). This is the user's account with you, not a Plaid `account_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_created_time: Option<chrono::DateTime<chrono::Utc>>,
    ///The total number of payments the end user has successfully completed on your platform since their account was created, across all payment methods. Excludes the payment being authorized, and excludes payments that were returned, charged back, or subsequently failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment_count: Option<i64>,
}
impl std::fmt::Display for TransferAuthorizationUserAttributes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
