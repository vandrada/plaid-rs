use serde::{Serialize, Deserialize};
///Result summary object specifying values for the `facial_duplicates` attributes of risk check.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskCheckFacialDuplicate {
    ///ID of the associated Identity Verification attempt.
    pub id: String,
    ///Whether this match occurred after the session was complete. For example, this would be `true` if a later session ended up matching this one.
    pub matched_after_completed: bool,
    ///Similarity score of the match. Ranges from 0 to 100.
    pub similarity: i64,
}
impl std::fmt::Display for RiskCheckFacialDuplicate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
