use serde::{Serialize, Deserialize};
use super::{FdxLifecycleEvent, FdxNotificationPayloadIdType};
///Custom key-value pairs payload for a notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FdxNotificationPayload {
    ///Details of consent or payment network identifier or other entity's revocation request or other lifecycle status change event
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<FdxLifecycleEvent>,
    ///ID for the origination entity related to the notification
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    ///Type of entity causing origination of a notification
    #[serde(rename = "idType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_type: Option<FdxNotificationPayloadIdType>,
}
impl std::fmt::Display for FdxNotificationPayload {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
