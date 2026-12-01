use serde::{Serialize, Deserialize};
///User email information.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientUserIdentityEmail {
    ///User's email.
    pub data: String,
    ///Indicates whether this is the primary email for the User.
    pub primary: bool,
}
impl std::fmt::Display for ClientUserIdentityEmail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
