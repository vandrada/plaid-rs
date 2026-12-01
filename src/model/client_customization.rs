use serde::{Serialize, Deserialize};
///Custom client fields
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientCustomization {
    ///Custom entity ID that maps to a merchant or counterparty. This is different from the `merchant_entity_id` as well as the `entity_id` on the counterparties object to meet client specific needs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_entity_id: Option<String>,
}
impl std::fmt::Display for ClientCustomization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
