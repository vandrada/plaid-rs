use serde::{Serialize, Deserialize};
use super::TrustIndexSubscore;
///Contains sub-score metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustIndexSubscores {
    ///Represents Trust Index Subscore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_account_insights: Option<TrustIndexSubscore>,
    ///Represents Trust Index Subscore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_and_connection: Option<TrustIndexSubscore>,
}
impl std::fmt::Display for TrustIndexSubscores {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
