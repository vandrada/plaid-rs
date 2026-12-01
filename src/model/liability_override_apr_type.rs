use serde::{Serialize, Deserialize};
///The type of balance to which the APR applies.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum LiabilityOverrideAprType {
    #[serde(rename = "balance_transfer_apr")]
    BalanceTransferApr,
    #[serde(rename = "cash_apr")]
    CashApr,
    #[serde(rename = "penalty_apr")]
    PenaltyApr,
    #[serde(rename = "purchase_apr")]
    PurchaseApr,
    #[serde(rename = "special")]
    Special,
}
