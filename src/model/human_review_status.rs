use serde::{Serialize, Deserialize};
/**The outcome of the human review check, when available. The following values are possible:


`success` - The document passed the check.

`failed` - The document failed the check.

`no_data` - The document was submitted, but the document specialist review was not completed in time.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum HumanReviewStatus {
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "no_data")]
    NoData,
}
