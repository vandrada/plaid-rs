use serde::{Serialize, Deserialize};
use super::{
    AddressMatchScore, EmailAddressMatchScore, NameMatchScore, PhoneNumberMatchScore,
};
///Scores for how closely the user's identity, as provided via `/user/create` or `/user/update`, matches the account owner information reported by the financial institution. Only present if the report was created with `include_identity_match` set to `true`, and omitted for accounts that were not scored. Within each score object, `score` is `null` when either the user or the financial institution did not provide that field.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportAccountIdentityMatch {
    ///Score found by matching address provided by the API with the address on the account at the financial institution. The score can range from 0 to 100 where 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub address: AddressMatchScore,
    ///Score found by matching email provided by the API with the email on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub email_address: EmailAddressMatchScore,
    ///Score found by matching name provided by the API with the name on the account at the financial institution. If the account contains multiple owners, the maximum match score is filled.
    pub legal_name: NameMatchScore,
    ///Score found by matching phone number provided by the API with the phone number on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub phone_number: PhoneNumberMatchScore,
}
impl std::fmt::Display for CraReportGetBaseReportAccountIdentityMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
