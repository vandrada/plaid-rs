use serde::{Serialize, Deserialize};
use super::{ProtectAppVisitEvent, ProtectUserSignInEvent, ProtectUserSignUpEvent};
///Event data for Protect events.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectEvent {
    ///This event type represents a user visiting the client application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_visit: Option<ProtectAppVisitEvent>,
    ///If present, contains the current Device Session ID from the Protect SDK.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_session_id: Option<String>,
    ///The timestamp of the event, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format, e.g. `"2017-09-14T14:42:19.350Z"`
    pub timestamp: chrono::DateTime<chrono::Utc>,
    ///This event type represents a user signing in to the application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_sign_in: Option<ProtectUserSignInEvent>,
    ///This event type represents a user signing up for the application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_sign_up: Option<ProtectUserSignUpEvent>,
}
impl std::fmt::Display for ProtectEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
