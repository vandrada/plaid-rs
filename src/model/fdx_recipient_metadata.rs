use serde::{Serialize, Deserialize};
///Recipient metadata fields that are defined by FDX.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FdxRecipientMetadata {
    ///The recipient's (application's) name, as displayed to your customers during the consent flow
    pub client_name: String,
    ///URL for the recipient's (application's) logo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo_uri: Option<String>,
    ///The recipient's (application's) identifier
    pub recipient_id: String,
    ///The recipient's (application's) legal entity name
    pub third_party_legal_name: String,
}
impl std::fmt::Display for FdxRecipientMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
