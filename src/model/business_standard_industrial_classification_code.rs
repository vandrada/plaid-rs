use serde::{Serialize, Deserialize};
///A related Standard Industrial Classification (SIC) code and its description.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessStandardIndustrialClassificationCode {
    ///A four-digit Standard Industrial Classification (SIC) code.
    pub code: String,
    ///Description of the SIC code. `null` when unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}
impl std::fmt::Display for BusinessStandardIndustrialClassificationCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
