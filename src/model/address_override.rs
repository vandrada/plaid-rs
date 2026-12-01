use serde::{Serialize, Deserialize};
use super::AddressDataOverride;
///A physical mailing address.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AddressOverride {
    ///Data about the components comprising an address.
    pub data: AddressDataOverride,
    ///When `true`, identifies the address as the primary address on an account.
    pub primary: bool,
}
impl std::fmt::Display for AddressOverride {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
