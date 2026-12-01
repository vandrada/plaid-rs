use serde::{Serialize, Deserialize};
///Data to populate as test transaction data.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomSandboxTransaction {
    ///The `account_id` of the account to add the transaction to, as returned by `/accounts/get`. If omitted, the transaction is added to the Item's checking account, or, for a custom Sandbox user, to the first depository account listed in its `override_accounts`, or its first account if it has no depository account. Student loan accounts don't accept custom transactions and return an `INVALID_ACCOUNT_ID` error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    ///The transaction amount. Can be negative.
    pub amount: f64,
    ///The date the transaction posted, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Posted date must be the present date or a date up to 730 days in the past. Future dates are not allowed.
    pub date_posted: chrono::NaiveDate,
    ///The date of the transaction, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Transaction date must be the present date or a date up to 730 days in the past. Future dates are not allowed.
    pub date_transacted: chrono::NaiveDate,
    ///The transaction description.
    pub description: String,
    ///The ISO-4217 format currency code for the transaction. Defaults to USD.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
}
impl std::fmt::Display for CustomSandboxTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
