use serde::{Serialize, Deserialize};
///EwaScore represents an earned wage access score for a specific advance amount range.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EwaScore {
    ///Float value representing the upper bound (exclusive) of the advance amount range associated with a specific EWA score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_amount: Option<f64>,
    ///Float value representing the lower bound (inclusive) of the advance amount range associated with a specific EWA score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lowest_amount: Option<f64>,
    ///EWA score for the corresponding amount bucket. Scores range from 1-99, where a higher score indicates a higher likelihood of repayment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
}
impl std::fmt::Display for EwaScore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
