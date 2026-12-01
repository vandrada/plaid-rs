use serde::{Serialize, Deserialize};
///A map of cash flow attributes, where the key is a string, and the value is a string, float, int, or boolean. The specific list of attributes will depend on the cash flow attributes version used. For a full list of all ~2,000 attributes, contact your account manager.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashflowAttributesSchema {}
impl std::fmt::Display for CashflowAttributesSchema {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
