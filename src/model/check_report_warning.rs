use serde::{Serialize, Deserialize};
use super::{Cause, CheckReportWarningCode};
///It is possible for a Check Report product to be returned with missing information. In such cases, the product will contain warning data in the response, indicating why some of the requested information could not be retrieved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckReportWarning {
    ///An error object and associated `item_id` used to identify a specific Item and error when a batch operation operating on multiple Items has encountered an error in one of the Items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    /**The warning code identifies a specific kind of warning.

`IDENTITY_UNAVAILABLE`:  Account-owner information is not available.

`TRANSACTIONS_UNAVAILABLE`: Transactions information associated with Credit and Depository accounts are unavailable.

`USER_FRAUD_ALERT`: The user has placed a fraud alert on their Plaid Check consumer report due to suspected fraud. Please note that when a fraud alert is in place, the recipient of the consumer report has an obligation to verify the consumer's identity.*/
    pub warning_code: CheckReportWarningCode,
    ///The warning type, which will always be `CHECK_REPORT_WARNING`
    pub warning_type: String,
}
impl std::fmt::Display for CheckReportWarning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
