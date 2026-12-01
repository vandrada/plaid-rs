use serde::{Serialize, Deserialize};
use super::IdNumberType;
///The ID number associated with a Beacon User.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeaconUserIdNumber {
    ///A globally unique and human readable ID type, specific to the country and document category. For more context on this field, see [Input Validation Rules](https://plaid.com/docs/identity-verification/hybrid-input-validation/#id-numbers).
    #[serde(rename = "type")]
    pub type_: IdNumberType,
    ///Value of the identity document typed in by the user. Alpha-numeric, with all formatting characters stripped. For specific format requirements by ID type, see [Input Validation Rules](https://plaid.com/docs/identity-verification/hybrid-input-validation/#id-numbers).
    pub value: String,
}
impl std::fmt::Display for BeaconUserIdNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
