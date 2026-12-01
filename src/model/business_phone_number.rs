use serde::{Serialize, Deserialize};
///Phone number associated with a business
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessPhoneNumber {
    ///Phone number in E.164 format
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}
impl std::fmt::Display for BusinessPhoneNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
