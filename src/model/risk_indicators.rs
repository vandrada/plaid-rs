use serde::{Serialize, Deserialize};
use super::{
    BankPenaltiesIndicators, GamblingIndicators, LoanDisbursementsIndicators,
    LoanPaymentsIndicators, NegativeBalanceInsights,
};
///Risk indicators focus on providing signal on the possibility of a borrower defaulting on their loan repayments by providing data points related to its payment behavior, debt, and other relevant financial information, helping lenders gauge the level of risk involved in a certain operation.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RiskIndicators {
    ///Insights into bank penalties and fees, including overdraft fees, NSF fees, and other bank-imposed charges.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_penalties: Option<BankPenaltiesIndicators>,
    ///Insights into gambling-related transactions, including frequency, amounts, and top merchants.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gambling: Option<GamblingIndicators>,
    ///Insights into loan disbursement transactions received by the user, tracking incoming funds from loan providers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_disbursements: Option<LoanDisbursementsIndicators>,
    ///Insights into loan payment transactions made by the user, tracking outgoing payments to loan providers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_payments: Option<LoanPaymentsIndicators>,
    ///Insights into negative balance occurrences, including frequency, duration, and minimum balance details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub negative_balance: Option<NegativeBalanceInsights>,
}
impl std::fmt::Display for RiskIndicators {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
