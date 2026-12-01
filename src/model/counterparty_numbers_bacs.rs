use serde::{Serialize, Deserialize};
///Identifying information for a UK bank account via Bacs.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CounterpartyNumbersBacs {
    ///The Bacs account number for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    ///The Bacs sort code for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_code: Option<String>,
}
impl std::fmt::Display for CounterpartyNumbersBacs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
