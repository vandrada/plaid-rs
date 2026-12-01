use serde::{Serialize, Deserialize};
use super::CraServicingSubscription;
///CraServicingSubscriptionGetResponse defines the response schema for `/cra/servicing/subscription/get`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscriptionGetResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A single CRA servicing subscription.
    pub subscription: CraServicingSubscription,
}
impl std::fmt::Display for CraServicingSubscriptionGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
