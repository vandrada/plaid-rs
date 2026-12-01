use serde::{Serialize, Deserialize};
///Additional details for receiver events. Currently always `null`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReceiverDetails {
    ///The available balance associated with the receiver event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_balance: Option<String>,
}
impl std::fmt::Display for ReceiverDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
