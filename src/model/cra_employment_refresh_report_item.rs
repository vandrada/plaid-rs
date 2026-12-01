use serde::{Serialize, Deserialize};
use super::CraEmploymentRefreshReportAccount;
///A representation of an Item within an Employment Refresh Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraEmploymentRefreshReportItem {
    ///Data about each of the accounts open on the Item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<CraEmploymentRefreshReportAccount>,
    ///The id of the financial institution associated with the Item.
    pub institution_id: String,
    ///The full financial institution name associated with the Item.
    pub institution_name: String,
    ///The `item_id` of the Item associated with this webhook, warning, or error
    pub item_id: String,
    ///The date and time when this Item's data was last retrieved from the financial institution, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format.
    pub last_update_time: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for CraEmploymentRefreshReportItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
