use serde::{Serialize, Deserialize};
use super::{BusinessOfficer, ResponseBusinessAddress};
///The business information that was used to perform the verification search
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessSearchTerms {
    ///Physical address of a business. Used for response schemas.
    pub address: ResponseBusinessAddress,
    ///Alternative business names that were submitted as search inputs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternative_names: Vec<String>,
    ///A valid email address. Must not have leading or trailing spaces and address must be RFC compliant. For more information, see [RFC 3696](https://datatracker.ietf.org/doc/html/rfc3696).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    ///The name of the business. Must have at least one character and a maximum length of 500 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The officers that were submitted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub officers: Vec<BusinessOfficer>,
    ///A phone number in E.164 format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    ///The TIN that was submitted, as 9 digits without a dash. `null` if no TIN was submitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tin: Option<String>,
    ///An 'http' or 'https' URL (must begin with either of those).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}
impl std::fmt::Display for BusinessSearchTerms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
