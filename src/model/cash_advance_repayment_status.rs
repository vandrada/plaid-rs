use serde::{Serialize, Deserialize};
/**The repayment status of a cash-advance.

`REPAID` - The cash-advance has been fully repaid.

`PARTIAL_PAYMENT` - A payment has been made on the cash-advance, but there is still an outstanding balance.

`UNPAID` - The cash-advance is past its due date and has not been repaid; the user is delinquent.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CashAdvanceRepaymentStatus {
    #[serde(rename = "REPAID")]
    Repaid,
    #[serde(rename = "PARTIAL_PAYMENT")]
    PartialPayment,
    #[serde(rename = "UNPAID")]
    Unpaid,
}
