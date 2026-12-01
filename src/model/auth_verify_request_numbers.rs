use serde::{Serialize, Deserialize};
use super::AuthVerifyNumbersAch;
///An object containing identifying account numbers for verification via Database Auth
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthVerifyRequestNumbers {
    ///ACH numbers for verification via Database Auth
    pub ach: AuthVerifyNumbersAch,
}
impl std::fmt::Display for AuthVerifyRequestNumbers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
