use serde::{Serialize, Deserialize};
use super::{
    AccountBase, AddressMatchScore, EmailAddressMatchScore, NameMatchScore,
    PhoneNumberMatchScore,
};
///Identity match scores for an account
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountIdentityMatchScore {
    ///A single account at a financial institution.
    #[serde(flatten)]
    pub account_base: AccountBase,
    ///Score found by matching address provided by the API with the address on the account at the financial institution. The score can range from 0 to 100 where 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub address: AddressMatchScore,
    ///Score found by matching email provided by the API with the email on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub email_address: EmailAddressMatchScore,
    ///Score found by matching name provided by the API with the name on the account at the financial institution. If the account contains multiple owners, the maximum match score is filled.
    pub legal_name: NameMatchScore,
    ///The last 2-4 alphanumeric characters of either the account's displayed mask or the account's official account number. Note that the mask may be non-unique between an Item's accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The name of the account, either assigned by the user or by the financial institution itself
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The official name of the account as given by the financial institution
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///Score found by matching phone number provided by the API with the phone number on the account at the financial institution. 100 is a perfect match and 0 is a no match. If the account contains multiple owners, the maximum match score is filled.
    pub phone_number: PhoneNumberMatchScore,
    ///The account holder name that was used for micro-deposit and/or database verification. Only returned for Auth Items created via micro-deposit or database verification. This name was manually-entered by the user during Link, unless it was otherwise provided via the `user.legal_name` request field in `/link/token/create` for the Link session that created the Item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification_name: Option<String>,
}
impl std::fmt::Display for AccountIdentityMatchScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
impl std::ops::Deref for AccountIdentityMatchScore {
    type Target = AccountBase;
    fn deref(&self) -> &Self::Target {
        &self.account_base
    }
}
impl std::ops::DerefMut for AccountIdentityMatchScore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.account_base
    }
}
