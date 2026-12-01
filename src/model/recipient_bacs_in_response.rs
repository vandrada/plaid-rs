use serde::{Serialize, Deserialize};
///An object containing a Bacs account number and sort code. If either value isn't available, it's returned as an empty string.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RecipientBacsInResponse {
    ///The account number of the account. Maximum of 10 characters.
    pub account: String,
    ///The 6-character sort code of the account.
    pub sort_code: String,
}
impl std::fmt::Display for RecipientBacsInResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
