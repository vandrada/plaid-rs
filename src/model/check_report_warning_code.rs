use serde::{Serialize, Deserialize};
/**The warning code identifies a specific kind of warning.

`IDENTITY_UNAVAILABLE`:  Account-owner information is not available.

`TRANSACTIONS_UNAVAILABLE`: Transactions information associated with Credit and Depository accounts are unavailable.

`USER_FRAUD_ALERT`: The user has placed a fraud alert on their Plaid Check consumer report due to suspected fraud. Please note that when a fraud alert is in place, the recipient of the consumer report has an obligation to verify the consumer's identity.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CheckReportWarningCode {
    #[serde(rename = "IDENTITY_UNAVAILABLE")]
    IdentityUnavailable,
    #[serde(rename = "TRANSACTIONS_UNAVAILABLE")]
    TransactionsUnavailable,
    #[serde(rename = "USER_FRAUD_ALERT")]
    UserFraudAlert,
}
