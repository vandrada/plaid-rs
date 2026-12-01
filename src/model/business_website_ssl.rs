use serde::{Serialize, Deserialize};
use super::BusinessCheckBooleanStatus;
///SSL status for the business website.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessWebsiteSsl {
    ///Tri-state boolean status, where `no_data` indicates the check could not determine a value.
    pub is_valid: BusinessCheckBooleanStatus,
}
impl std::fmt::Display for BusinessWebsiteSsl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
