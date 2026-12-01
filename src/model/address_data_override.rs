use serde::{Serialize, Deserialize};
///Data about the components comprising an address.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AddressDataOverride {
    ///The full city name
    pub city: String,
    ///The ISO 3166-1 alpha-2 country code
    pub country: String,
    ///The postal code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    /**The region or state.
Example: `"NC"`*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /**The full street address
Example: `"564 Main Street, APT 15"`*/
    pub street: String,
}
impl std::fmt::Display for AddressDataOverride {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
