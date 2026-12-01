use serde::{Serialize, Deserialize};
use super::CraServicingSubscription;
///CraServicingSubscriptionListResponse defines the response schema for `/cra/servicing/subscription/list`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraServicingSubscriptionListResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///All CRA servicing subscriptions for the user, across scopes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subscriptions: Vec<CraServicingSubscription>,
}
impl std::fmt::Display for CraServicingSubscriptionListResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
