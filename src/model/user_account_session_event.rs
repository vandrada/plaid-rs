use serde::{Serialize, Deserialize};
///Event data for user account session tracking
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserAccountSessionEvent {
    ///The name of the event.
    pub name: String,
    ///Optional outcome of the event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    ///The timestamp when the event occurred in ISO 8601 format.
    pub timestamp: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for UserAccountSessionEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
