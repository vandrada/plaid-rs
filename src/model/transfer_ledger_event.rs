use serde::{Serialize, Deserialize};
///Represents a ledger event in the Transfers API.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferLedgerEvent {
    ///The amount of the ledger event as a decimal string.
    pub amount: String,
    ///The new available balance after this event.
    pub available_balance: String,
    ///A description of the ledger event.
    pub description: String,
    ///Plaid's unique identifier for this ledger event.
    pub ledger_event_id: String,
    ///The ID of the ledger this event belongs to.
    pub ledger_id: String,
    ///The new pending balance after this event.
    pub pending_balance: String,
    ///The ID of the refund source that triggered this ledger event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refund_id: Option<String>,
    ///The ID of the sweep source that triggered this ledger event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweep_id: Option<String>,
    ///The datetime when this ledger event occurred.
    pub timestamp: chrono::DateTime<chrono::Utc>,
    ///The ID of the transfer source that triggered this ledger event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transfer_id: Option<String>,
    ///The type of ledger event. One of `transfer`, `refund`, `deposit`, `withdrawal`, `distribution`, or `manual_adjustment`.
    #[serde(rename = "type")]
    pub type_: String,
}
impl std::fmt::Display for TransferLedgerEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
