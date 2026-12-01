use serde::{Serialize, Deserialize};
use super::PlaidErrorType;
///An error object plus the `item_id` of an Item that the end user can repair via Link [update mode](https://plaid.com/docs/link/update-mode). The `error_code` will be in the `ITEM_LOGIN_REQUIRED` family.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckReportRepairableItem {
    ///A user-friendly representation of the error code. `null` if the error is not related to user action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_message: Option<String>,
    ///The particular error code. Safe for programmatic use.
    pub error_code: String,
    ///A developer-friendly representation of the error code. This may change over time and is not safe for programmatic use.
    pub error_message: String,
    ///A broad categorization of the error. Safe for programmatic use.
    pub error_type: PlaidErrorType,
    ///The `item_id` of the Item associated with this webhook, warning, or error
    pub item_id: String,
}
impl std::fmt::Display for CheckReportRepairableItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
