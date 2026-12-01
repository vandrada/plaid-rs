use serde::{Serialize, Deserialize};
///The category of an income stream.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CashAdvanceIncomeCategory {
    ///The primary income category, for example `EARNED_INCOME`, `RETIREMENT`, or `BENEFITS`. `null` if the category could not be determined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
}
impl std::fmt::Display for CashAdvanceIncomeCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
