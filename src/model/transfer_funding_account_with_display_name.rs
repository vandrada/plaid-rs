use serde::{Serialize, Deserialize};
///The originator's funding account, linked with Plaid Link or `/transfer/migrate_account`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferFundingAccountWithDisplayName {}
impl std::fmt::Display for TransferFundingAccountWithDisplayName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
