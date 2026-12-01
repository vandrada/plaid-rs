use serde::{Serialize, Deserialize};
use super::{PersonalFinanceCategoryVersion, TransactionStream};
///ProcessorTransactionsRecurringGetResponse defines the response schema for `/processor/transactions/recurring/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorTransactionsRecurringGetResponse {
    ///An array of inflow transaction streams.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inflow_streams: Vec<TransactionStream>,
    ///An array of expense transaction streams.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outflow_streams: Vec<TransactionStream>,
    /**Indicates which version of the personal finance category taxonomy is being used. [View PFCv2 and PFCv1 taxonomies](https://plaid.com/documents/pfc-taxonomy-all.csv).

If you enabled Transactions or Enrich before December 3, 2025 you will receive the `v1` taxonomy by default and may request `v2` by explicitly setting this field to `v2` in the request.

If you enabled Transactions or Enrich on or after December 3, 2025, you may only receive the `v2` taxonomy.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_finance_category_version: Option<PersonalFinanceCategoryVersion>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Timestamp in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format (`YYYY-MM-DDTHH:mm:ssZ`) indicating the last time transaction streams for the given account were updated on
    pub updated_datetime: chrono::DateTime<chrono::Utc>,
}
impl std::fmt::Display for ProcessorTransactionsRecurringGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
