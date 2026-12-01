use serde::{Serialize, Deserialize};
use super::HumanReviewStatus;
///Details about the human review check, which refers to a check that is performed by a document specialist.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HumanReview {
    /**The outcome of the human review check, when available. The following values are possible:


`success` - The document passed the check.

`failed` - The document failed the check.

`no_data` - The document was submitted, but the document specialist review was not completed in time.*/
    pub status: HumanReviewStatus,
}
impl std::fmt::Display for HumanReview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
