use serde::{Serialize, Deserialize};
///Webhook code for a Cash Flow Updates event.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashFlowUpdatesEventWebhookCodes {
    #[serde(rename = "LARGE_DEPOSIT_DETECTED")]
    LargeDepositDetected,
    #[serde(rename = "LOW_BALANCE_DETECTED")]
    LowBalanceDetected,
    #[serde(rename = "NEW_LOAN_PAYMENT_DETECTED")]
    NewLoanPaymentDetected,
    #[serde(rename = "NSF_OVERDRAFT_DETECTED")]
    NsfOverdraftDetected,
}
