use serde::{Serialize, Deserialize};
///Bank account information associated with the incident.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProtectBankAccount {
    ///Plaid's unique identifier for the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    ///Full account number of the bank account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    ///Routing number of the bank account. Must be present if `account_number` is present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub routing_number: Option<String>,
}
impl std::fmt::Display for ProtectBankAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
