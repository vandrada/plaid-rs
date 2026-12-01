use serde::{Serialize, Deserialize};
use super::{BusinessAddressDeliverability, BusinessEntitySource};
///An address the data provider attributes to the business. The provider returns a single street line, so `street2` is always `null`. `country` is always `US`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessDetailAddress {
    ///City from the address. A string with at least one non-whitespace alphabetical character, with a max length of 100 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    ///Valid, capitalized, two-letter ISO code representing the country of this object. Must be in ISO 3166-1 alpha-2 form.
    pub country: String,
    ///Delivery details for the address, as reported by the data provider.
    pub deliverability: BusinessAddressDeliverability,
    ///Whether the data provider reported this as the business's primary address.
    pub is_primary: bool,
    ///The latitude of the address. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    ///The longitude of the address. `null` when not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    ///The postal code for the associated address. Between 2 and 10 alphanumeric characters. For US-based addresses this must be 5 numeric digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    ///A subdivision code. "Subdivision" is a generic term for "state", "province", "prefecture", "zone", etc. For the list of valid codes, see [country subdivision codes](https://plaid.com/documents/country_subdivision_codes.json). Country prefixes are omitted, since they are inferred from the `country` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    ///Where the data provider found the address. Empty when the provider did not say.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<BusinessEntitySource>,
    ///The primary street portion of an address. If an address is provided, this field will always be filled. A string with at least one non-whitespace alphabetical character, with a max length of 80 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    ///Extra street information, like an apartment or suite number. If provided, a string with at least one non-whitespace character, with a max length of 50 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street2: Option<String>,
}
impl std::fmt::Display for BusinessDetailAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
