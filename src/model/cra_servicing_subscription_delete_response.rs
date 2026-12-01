use serde::{Serialize, Deserialize};
///CraServicingSubscriptionDeleteResponse defines the response schema for `/cra/servicing/subscription/delete`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraServicingSubscriptionDeleteResponse {
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///A CRA servicing subscription identifier, in the format `cra-sub-<environment>-<uuid>`.
    pub subscription_id: String,
}
impl std::fmt::Display for CraServicingSubscriptionDeleteResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
