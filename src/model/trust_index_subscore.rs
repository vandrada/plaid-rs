use serde::{Serialize, Deserialize};
///Represents Trust Index Subscore.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustIndexSubscore {
    ///The subscore score.
    pub score: i64,
}
impl std::fmt::Display for TrustIndexSubscore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
