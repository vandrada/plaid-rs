use serde::{Serialize, Deserialize};
use super::{CreditCategory, Location};
///A transaction in a Home Lending VOA report returned by `/cra/report/get`. Employment Refresh contains only deposits and omits VOA-only fields.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingVoaTransaction {
    ///The ID of the account in which this transaction occurred.
    pub account_id: String,
    ///The name of the account owner. This field is not typically populated and only relevant when dealing with sub-accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_owner: Option<String>,
    ///The settled value of the transaction, denominated in the transaction's currency, as stated in `iso_currency_code` or `unofficial_currency_code`. Positive values when money moves out of the account; negative values when money moves in. For example, debit card purchases are positive; credit card payments, direct deposits, and refunds are negative. Omitted in the Employment Refresh format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///The check number of the transaction. Only populated for check transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_number: Option<String>,
    /**Information describing the intent of the transaction. Most relevant for credit use cases, but not limited to such use cases.

See the [`taxonomy csv file`](https://plaid.com/documents/credit-category-taxonomy.csv) for a full list of credit categories.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit_category: Option<CreditCategory>,
    ///For pending transactions, the date that the transaction occurred; for posted transactions, the date that the transaction posted. Returned in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD).
    pub date: chrono::NaiveDate,
    ///The date on which the transaction took place, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (YYYY-MM-DD). `null` if the financial institution did not provide it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_transacted: Option<chrono::NaiveDate>,
    ///The ISO 4217 currency code of the amount or balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    ///A representation of where the transaction took place. Omitted in the Employment Refresh format and when location data is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    ///The merchant name, as enriched by Plaid. `null` for transactions with no meaningful merchant, such as checks or account transfers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<String>,
    ///The string returned by the financial institution to describe the transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_description: Option<String>,
    ///When `true`, identifies the transaction as pending or unsettled. Pending transaction details (`amount`, `merchant_name`, `credit_category`) may change before they are settled.
    pub pending: bool,
    ///The unique ID of the transaction. Like all Plaid identifiers, the `transaction_id` is case sensitive.
    pub transaction_id: String,
    /**The unofficial currency code associated with the amount or balance. Always `null` if `iso_currency_code` is non-null.
Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CraReportGetHomeLendingVoaTransaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
