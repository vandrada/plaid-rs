use serde::{Serialize, Deserialize};
use super::{BaseReportWarningCode, Cause};
///It is possible for a Base Report to be returned with missing account owner information. In such cases, the Base Report will contain warning data in the response, indicating why obtaining the owner information failed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseReportWarning {
    ///An error object and associated `item_id` used to identify a specific Item and error when a batch operation operating on multiple Items has encountered an error in one of the Items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    /**The warning code identifies a specific kind of warning.

`IDENTITY_UNAVAILABLE`: Account-owner information is not available.

`TRANSACTIONS_UNAVAILABLE`: Transactions information associated with Credit and Depository accounts are unavailable.

`USER_FRAUD_ALERT`: The User has placed a fraud alert on their Plaid Check consumer report due to suspected fraud. Note: when a fraud alert is in place, the recipient of the consumer report has an obligation to verify the consumer's identity.*/
    pub warning_code: BaseReportWarningCode,
    ///The warning type, which will always be `BASE_REPORT_WARNING`
    pub warning_type: String,
}
impl std::fmt::Display for BaseReportWarning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
