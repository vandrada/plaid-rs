use serde::{Serialize, Deserialize};
use super::{LoanCompoundingPeriod, LoanInterestRate, LoanPaymentFrequency};
///Contains details about a closed-end loan account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoanLiability {
    ///The ID of the account that this liability belongs to.
    pub account_id: String,
    ///The account number of the loan. For some institutions, this may be a masked version of the number (e.g., the last 4 digits instead of the entire number).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    ///The frequency at which interest is compounded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compounding_period: Option<LoanCompoundingPeriod>,
    ///Information about the interest rate on a loan or line of credit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_rate: Option<LoanInterestRate>,
    ///The amount of the most recent payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    ///The date of the most recent payment, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::NaiveDate>,
    ///The length of the loan term in months.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_term_months: Option<i64>,
    ///The date on which the loan is scheduled to be fully paid, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maturity_date: Option<chrono::NaiveDate>,
    ///The amount of the next scheduled payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    ///The due date of the next payment, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_due_date: Option<chrono::NaiveDate>,
    ///The date on which the loan was originated, in ISO 8601 format (YYYY-MM-DD).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origination_date: Option<chrono::NaiveDate>,
    ///The original principal amount of the loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origination_principal_amount: Option<f64>,
    ///The total number of payments scheduled for the loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_count: Option<i64>,
    ///The frequency at which payments are scheduled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_frequency: Option<LoanPaymentFrequency>,
    ///The amount required to fully pay off the loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payoff_amount: Option<f64>,
    ///The outstanding principal balance of the loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
    ///The year-to-date interest paid on the loan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ytd_interest_paid: Option<f64>,
}
impl std::fmt::Display for LoanLiability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
