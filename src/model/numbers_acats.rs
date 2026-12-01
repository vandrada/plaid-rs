use serde::{Serialize, Deserialize};
///Identifying information for transferring holdings to an investment account via ACATS.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NumbersAcats {
    ///The full account number for the account
    pub account: String,
    ///The Plaid account ID associated with the account numbers
    pub account_id: String,
    ///Identifiers for the clearinghouses that are associated with the account in order of relevance. If this array is empty, call `/institutions/get_by_id` with the `item.institution_id` to get the DTC number.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dtc_numbers: Vec<String>,
}
impl std::fmt::Display for NumbersAcats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
