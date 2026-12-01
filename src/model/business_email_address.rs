use serde::{Serialize, Deserialize};
///Email address associated with a business
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessEmailAddress {
    ///Email address of the business
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
}
impl std::fmt::Display for BusinessEmailAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
