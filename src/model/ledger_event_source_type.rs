use serde::{Serialize, Deserialize};
/**Source of the ledger event.

`"TRANSFER"` - The source of the ledger event is a transfer

`"SWEEP"` - The source of the ledger event is a sweep

`"REFUND"` - The source of the ledger event is a refund*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LedgerEventSourceType {
    #[serde(rename = "TRANSFER")]
    Transfer,
    #[serde(rename = "SWEEP")]
    Sweep,
    #[serde(rename = "REFUND")]
    Refund,
}
