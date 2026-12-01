use serde::{Serialize, Deserialize};
use super::{
    WalletTransactionCounterpartyBacsInResponse,
    WalletTransactionCounterpartyInternational,
};
///The counterparty's bank account numbers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WalletTransactionCounterpartyNumbersInResponse {
    ///The account number and sort code of the counterparty's account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bacs: Option<WalletTransactionCounterpartyBacsInResponse>,
    ///International Bank Account Number for a Wallet Transaction
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub international: Option<WalletTransactionCounterpartyInternational>,
}
impl std::fmt::Display for WalletTransactionCounterpartyNumbersInResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
