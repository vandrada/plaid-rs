use serde::{Serialize, Deserialize};
///An insight that can be detected by the Cash Flow Updates product
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashFlowInsight {
    #[serde(rename = "LARGE_DEPOSIT_DETECTED")]
    LargeDepositDetected,
    #[serde(rename = "LOW_BALANCE_DETECTED")]
    LowBalanceDetected,
    #[serde(rename = "NEW_LOAN_PAYMENT_DETECTED")]
    NewLoanPaymentDetected,
    #[serde(rename = "NSF_OVERDRAFT_DETECTED")]
    NsfOverdraftDetected,
}
