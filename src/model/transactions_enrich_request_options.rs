use serde::{Serialize, Deserialize};
use super::PersonalFinanceCategoryVersion;
///An optional object to be used with the request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionsEnrichRequestOptions {
    /**Include `legacy_category` and `legacy_category_id` in the response (in addition to the default `personal_finance_category`).

Categories are based on Plaid's legacy taxonomy. For a full list of legacy categories, see [`/categories/get`](https://plaid.com/docs/api/products/transactions/#categoriesget).*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_legacy_category: Option<bool>,
    /**Indicates which version of the personal finance category taxonomy is being used. [View PFCv2 and PFCv1 taxonomies](https://plaid.com/documents/pfc-taxonomy-all.csv).

If you enabled Transactions or Enrich before December 3, 2025 you will receive the `v1` taxonomy by default and may request `v2` by explicitly setting this field to `v2` in the request.

If you enabled Transactions or Enrich on or after December 3, 2025, you may only receive the `v2` taxonomy.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_finance_category_version: Option<PersonalFinanceCategoryVersion>,
}
impl std::fmt::Display for TransactionsEnrichRequestOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
