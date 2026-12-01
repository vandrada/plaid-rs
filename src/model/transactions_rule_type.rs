use serde::{Serialize, Deserialize};
/**Transaction rule's match type. For `TRANSACTION_ID` field, `EXACT_MATCH` is available.
`TRANSACTION_ID` matches are case sensitive; `MERCHANT_NAME` matches are case insensitive.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum TransactionsRuleType {
    #[serde(rename = "EXACT_MATCH")]
    ExactMatch,
    #[serde(rename = "SUBSTRING_MATCH")]
    SubstringMatch,
}
