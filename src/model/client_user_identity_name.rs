use serde::{Serialize, Deserialize};
///User name information.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientUserIdentityName {
    ///User's family name.
    pub family_name: String,
    ///User's given name.
    pub given_name: String,
}
impl std::fmt::Display for ClientUserIdentityName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
