use serde::{Serialize, Deserialize};
///ACH numbers for verification via Database Auth
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuthVerifyNumbersAch {
    ///Account's account number
    pub account: String,
    ///Account's routing number
    pub routing: String,
}
impl std::fmt::Display for AuthVerifyNumbersAch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
