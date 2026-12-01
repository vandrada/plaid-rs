use serde::{Serialize, Deserialize};
use super::TrustIndexSubscores;
///Represents a calculated Trust Index Score.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustIndex {
    ///The versioned name of the Trust Index model used for scoring.
    pub model: String,
    ///The overall trust index score.
    pub score: i64,
    ///Contains sub-score metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscores: Option<TrustIndexSubscores>,
}
impl std::fmt::Display for TrustIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
