use serde::{Serialize, Deserialize};
///User address information.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientUserIdentityAddress {
    ///City name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    ///Country code.
    pub country: String,
    ///Postal or ZIP code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    ///Indicates whether this is the primary address for the User.
    pub primary: bool,
    ///State, province or region.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    ///First line of street address.
    #[serde(rename = "street_1")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street1: Option<String>,
    ///Second line of street address.
    #[serde(rename = "street_2")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street2: Option<String>,
}
impl std::fmt::Display for ClientUserIdentityAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
