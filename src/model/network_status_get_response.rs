use serde::{Serialize, Deserialize};
use super::{NetworkStatusGetResponseLayer, NetworkStatusGetResponseNetworkStatus};
///NetworkStatusGetResponse defines the response schema for `/network/status/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStatusGetResponse {
    ///An object representing Layer-related metadata for the requested user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<NetworkStatusGetResponseLayer>,
    ///Enum representing the overall network status of the user.
    pub network_status: NetworkStatusGetResponseNetworkStatus,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for NetworkStatusGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
