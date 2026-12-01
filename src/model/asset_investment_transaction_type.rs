use serde::{Serialize, Deserialize};
///Asset Investment Transaction Type Enumerated derived by Vendor.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AssetInvestmentTransactionType {
    Buy,
    Sell,
    Dividends,
    Interest,
    Transfers,
    Reinvestments,
    FundsReceived,
    Other,
}
