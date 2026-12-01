use serde::{Serialize, Deserialize};
///A related Merchant Category Code (MCC) and its description.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessMerchantCategoryCode {
    ///A four-digit Merchant Category Code (MCC).
    pub code: String,
    ///Description of the MCC code. `null` when unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
impl std::fmt::Display for BusinessMerchantCategoryCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
