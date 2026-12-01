use serde::{Serialize, Deserialize};
/**Result of payee verification check for EUR and GBP payouts. Payee verification checks whether the payee name provided matches the account holder name at the destination institution.

`FULL_MATCH`: The payee name fully matches the account holder.

`PARTIAL_MATCH`: The payee name partially matches the account holder.

`NO_MATCH`: The payee name does not match the account holder.

`ERROR`: An error occurred during payee verification.

`CHECK_NOT_POSSIBLE`: Payee verification could not be performed.

This field is only populated for applicable EUR and GBP payout transactions and will be `null` for other transaction types.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum WalletTransactionPayeeVerificationStatus {
    #[serde(rename = "FULL_MATCH")]
    FullMatch,
    #[serde(rename = "PARTIAL_MATCH")]
    PartialMatch,
    #[serde(rename = "NO_MATCH")]
    NoMatch,
    #[serde(rename = "ERROR")]
    Error,
    #[serde(rename = "CHECK_NOT_POSSIBLE")]
    CheckNotPossible,
}
