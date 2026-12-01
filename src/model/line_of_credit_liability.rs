use serde::{Serialize, Deserialize};
use super::{Apr, LoanInterestRate};
///Contains details about a line of credit account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineOfCreditLiability {
    ///The ID of the account that this liability belongs to.
    pub account_id: String,
    ///The various interest rates that apply to the account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aprs: Vec<Apr>,
    ///The amount of credit currently available on the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<f64>,
    ///The maximum amount of credit available on the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<f64>,
    ///The date on which the draw period ends, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draw_period_end_date: Option<chrono::NaiveDate>,
    ///The finance charges assessed on the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finance_charges: Option<f64>,
    ///Information about the interest rate on a loan or line of credit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_rate: Option<LoanInterestRate>,
    ///The amount of the most recent payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    ///The date of the most recent payment, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::NaiveDate>,
    ///The total amount owed as of the last statement issued.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_statement_balance: Option<f64>,
    ///The date of the last statement, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_statement_issue_date: Option<chrono::NaiveDate>,
    ///The minimum payment due for the next billing cycle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_payment_amount: Option<f64>,
    ///The amount of the next scheduled payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    ///The due date of the next payment, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_due_date: Option<chrono::NaiveDate>,
    ///The amount of the payment that is currently past due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,
    ///The outstanding principal balance on the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
}
impl std::fmt::Display for LineOfCreditLiability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
