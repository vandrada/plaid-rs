use serde::{Serialize, Deserialize};
use super::{BusinessOfficer, RequestBusinessAddress};
///Business information provided in the verification request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessVerificationCreateRequestBusiness {
    ///Physical address of a business. Used for input requests.
    pub address: RequestBusinessAddress,
    ///The name of the business. Must have at least one character and a maximum length of 500 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative_name: Option<String>,
    ///A valid email address. Must not have leading or trailing spaces and address must be RFC compliant. For more information, see [RFC 3696](https://datatracker.ietf.org/doc/html/rfc3696).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    ///The name of the business. Must have at least one character and a maximum length of 500 characters.
    pub name: String,
    ///Officers of the business, used to check that the people listed match public records. At most 10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub officers: Option<Vec<BusinessOfficer>>,
    ///A phone number in E.164 format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    ///The business's Taxpayer Identification Number (TIN), such as an Employer Identification Number (EIN), as 9 digits. An EIN may include a dash after the first two digits, such as `12-3456789`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tin: Option<String>,
    ///An 'http' or 'https' URL (must begin with either of those).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
}
impl std::fmt::Display for BusinessVerificationCreateRequestBusiness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
