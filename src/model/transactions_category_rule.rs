use serde::{Serialize, Deserialize};
use super::TransactionsRuleDetails;
///A representation of a transactions category rule.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionsCategoryRule {
    ///Date and time when a rule was created in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format ( `YYYY-MM-DDTHH:mm:ssZ` ).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<chrono::DateTime<chrono::Utc>>,
    ///A unique identifier of the rule created
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /**A personal finance detailed category.
See the [taxonomy csv file](https://plaid.com/documents/pfc-taxonomy-all.csv) for a full list of personal finance categories.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pfc_detailed_category: Option<String>,
    /**A personal finance primary category.
See the [taxonomy csv file](https://plaid.com/documents/pfc-taxonomy-all.csv) for a full list of personal finance categories.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pfc_primary_category: Option<String>,
    ///A representation of transactions rule details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule_details: Option<TransactionsRuleDetails>,
    ///Date and time when a rule was last updated in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) format ( `YYYY-MM-DDTHH:mm:ssZ` ).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,
    ///The Plaid-generated unique identifier for the end user this rule belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}
impl std::fmt::Display for TransactionsCategoryRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
