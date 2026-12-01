use serde::{Serialize, Deserialize};
///Website associated with a business
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessWebsite {
    ///URL of the business website
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}
impl std::fmt::Display for BusinessWebsite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
