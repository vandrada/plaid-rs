use serde::{Serialize, Deserialize};
///The recommendation result for that date.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RecommendationString {
    #[serde(rename = "RECOMMENDED")]
    Recommended,
    #[serde(rename = "NOT_RECOMMENDED")]
    NotRecommended,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
