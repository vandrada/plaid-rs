use serde::{Serialize, Deserialize};
use super::{ConnectedApplication, DisconnectedApplication};
///Describes the connected application for a particular end user.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ItemApplicationListResponse {
    ///A list of connected applications.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub applications: Vec<ConnectedApplication>,
    ///A list of applications that the user previously connected and has since disconnected. Disconnected applications carry no `scopes` or `created_at`, since the user has revoked their access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disconnected_applications: Option<Vec<DisconnectedApplication>>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}
impl std::fmt::Display for ItemApplicationListResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
