use serde::{Serialize, Deserialize};
/**The income category for a given stream. The streams returned in the response will be filtered based on these primary and secondary income categories.

See the [Income V2 Category Taxonomy](https://plaid.com/documents/income-v2-category-taxonomy.csv) for a full list of income categories.*/
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeCategory {
    ///A high level category that communicates the broad category of the stream.
    pub primary: String,
    ///A granular category conveying the stream's intent.
    pub secondary: String,
}
impl std::fmt::Display for CraVerificationIncomeCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
