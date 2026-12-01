use serde::{Serialize, Deserialize};
use super::{
    ClientUserIdentityAddress, ClientUserIdentityEmail, ClientUserIdentityName,
    ClientUserIdentityPhoneNumber, UserIdNumber,
};
///The identity fields associated with a user. For a user to be eligible for a Plaid Check Consumer Report, all fields are required except `id_numbers`. Providing a partial SSN is strongly recommended, and improves the accuracy of matching user records during compliance processes such as file disclosure, dispute, or security freeze requests. If creating a report that will be shared with GSEs such as Fannie or Freddie, a full Social Security Number must be provided via the `id_numbers` field.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientUserIdentity {
    ///The user's addresses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<ClientUserIdentityAddress>>,
    ///The user's date of birth, to be provided in the format "yyyy-mm-dd".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<chrono::NaiveDate>,
    ///The user's emails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<ClientUserIdentityEmail>>,
    ///The user's ID numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_numbers: Option<Vec<UserIdNumber>>,
    ///User name information.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<ClientUserIdentityName>,
    ///The user's phone numbers, in E.164 format: +{countrycode}{number}. For example: "+14157452130". Phone numbers provided in other formats will be parsed on a best-effort basis. Phone number input is validated against valid number ranges; number strings that do not match a real-world phone numbering scheme may cause the request to fail, even in the Sandbox test environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_numbers: Option<Vec<ClientUserIdentityPhoneNumber>>,
}
impl std::fmt::Display for ClientUserIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
