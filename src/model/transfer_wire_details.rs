use serde::{Serialize, Deserialize};
///Information specific to wire transfers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferWireDetails {
    ///Additional information from the wire originator to the beneficiary. Max 140 characters; no single word may exceed 35 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_to_beneficiary: Option<String>,
    ///The fee amount deducted from the original transfer during a wire return, if applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wire_return_fee: Option<String>,
}
impl std::fmt::Display for TransferWireDetails {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
