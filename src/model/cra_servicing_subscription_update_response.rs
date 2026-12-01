use serde::{Serialize, Deserialize};
///CraServicingSubscriptionUpdateResponse defines the response schema for `/cra/servicing/subscription/update`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraServicingSubscriptionUpdateResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A CRA servicing subscription identifier, in the format `cra-sub-<environment>-<uuid>`.
    pub subscription_id: String,
}
impl std::fmt::Display for CraServicingSubscriptionUpdateResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
