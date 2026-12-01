use serde::{Serialize, Deserialize};
///The possible types of identity data that may have changed.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum IdentityUpdateTypes {
    #[serde(rename = "addresses")]
    Addresses,
    #[serde(rename = "emails")]
    Emails,
    #[serde(rename = "names")]
    Names,
    #[serde(rename = "phone_numbers")]
    PhoneNumbers,
}
