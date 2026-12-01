use serde::{Serialize, Deserialize};
use super::{BusinessAccount, CashflowReportTransaction, Item};
///CashflowReportGetResponse defines the response schema for `/cashflow_report/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CashflowReportGetResponse {
    ///An array containing the `accounts` associated with the Item for which transactions are being returned. Each transaction can be mapped to its corresponding account via the `account_id` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<BusinessAccount>,
    ///Represents if more than requested count of transactions exists to be fetched
    pub has_more: bool,
    ///Metadata about the Item.
    pub item: Item,
    ///The last successful update time in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format ( `YYYY-MM-DDTHH:mm:ssZ` )
    pub last_successful_update_time: chrono::DateTime<chrono::Utc>,
    ///Cursor used for fetching any future updates after the latest update provided in this response.
    pub next_cursor: String,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///The total number of transactions available within the date range specified. If `total_transactions` is larger than the size of the `transactions` array, more transactions are available and can be fetched using the `cursor` parameter.
    pub total_transactions: i64,
    ///An array containing transactions from the account. Transactions are returned in reverse chronological order, with the most recent at the beginning of the array. The maximum number of transactions returned is determined by the `count` parameter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<CashflowReportTransaction>,
}
impl std::fmt::Display for CashflowReportGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
