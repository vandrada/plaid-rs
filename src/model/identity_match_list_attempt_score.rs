use serde::{Serialize, Deserialize};
use super::{
    AddressMatchScore, EmailAddressMatchScore, NameMatchScore, PhoneNumberMatchScore,
};
///Identity Match scores for one account. Scores compare the user identity data supplied for the Link session through `/link/token/create` with the account owner information from the financial institution.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IdentityMatchListAttemptScore {
    ///Account ID for the account that was scored. Null if the ID is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    ///Score found by matching address provided by the API with the address on the account at the financial institution. The score can range from 0 to 100 where 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub address: AddressMatchScore,
    ///Score found by matching email provided by the API with the email on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub email_address: EmailAddressMatchScore,
    ///Score found by matching name provided by the API with the name on the account at the financial institution. If the account contains multiple owners, the maximum match score is filled.
    pub legal_name: NameMatchScore,
    ///Score found by matching phone number provided by the API with the phone number on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub phone_number: PhoneNumberMatchScore,
}
impl std::fmt::Display for IdentityMatchListAttemptScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
