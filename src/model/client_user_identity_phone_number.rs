use serde::{Serialize, Deserialize};
///User phone number information.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientUserIdentityPhoneNumber {
    ///User's phone number.
    pub data: String,
    ///Indicates whether this is the primary phone number for the User.
    pub primary: bool,
}
impl std::fmt::Display for ClientUserIdentityPhoneNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
