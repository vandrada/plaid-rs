use serde::{Serialize, Deserialize};
use super::CraVerificationIncomeAccount;
///The details and metadata for an end user's Item within the Home Lending Income Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeItem {
    ///The Item's accounts that have bank income data.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<CraVerificationIncomeAccount>,
    ///The unique identifier of the institution associated with the Item.
    pub institution_id: String,
    ///The name of the institution associated with the Item.
    pub institution_name: String,
    ///The `item_id` of the Item associated with this webhook, warning, or error
    pub item_id: String,
    ///The time when this Item's data was last retrieved from the financial institution.
    pub last_updated_time: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for CraVerificationIncomeItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
