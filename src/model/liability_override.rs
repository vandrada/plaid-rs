use serde::{Serialize, Deserialize};
use super::{
    AddressDataOverride, LiabilityOverrideApr, LiabilityOverrideInterestRate, PslfStatus,
    StudentLoanRepaymentModel, StudentLoanStatus,
};
///Used to configure Sandbox test data for the Liabilities product
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiabilityOverride {
    ///Override the `account_number` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_number: Option<String>,
    ///Override the `aprs` field. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aprs: Option<Vec<LiabilityOverrideApr>>,
    ///Override the `available_credit` field. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_credit: Option<f64>,
    ///The balance transfer APR percentage value, between 0 and 100. Can only be set if `type` is `credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balance_transfer_apr: Option<f64>,
    ///The cash APR percentage value, between 0 and 100. Can only be set if `type` is `credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cash_apr: Option<f64>,
    ///Override the `compounding_period` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compounding_period: Option<String>,
    ///Override the `credit_limit` field. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit_limit: Option<f64>,
    ///Override the `draw_period_end_date` field, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draw_period_end_date: Option<chrono::NaiveDate>,
    ///Override the `expected_payoff_date` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_payoff_date: Option<chrono::NaiveDate>,
    ///Override the `finance_charges` field. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finance_charges: Option<f64>,
    ///Override the `guarantor` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guarantor: Option<String>,
    ///If set, interest capitalization begins at the given number of months after loan origination. By default interest is never capitalized. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_capitalization_grace_period_months: Option<i64>,
    ///Override the `interest_rate` field. Can only be set if `type` is `loan` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interest_rate: Option<LiabilityOverrideInterestRate>,
    ///Override the `is_federal` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_federal: Option<bool>,
    ///Override the `is_overdue` field. Can only be set if `type` is `credit` or `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_overdue: Option<bool>,
    ///Override the `last_payment_amount` field. Can only be set if `type` is `credit`, `loan`, or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_amount: Option<f64>,
    ///Override the `last_payment_date` field, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `loan` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_payment_date: Option<chrono::NaiveDate>,
    ///Override the `last_statement_balance` field. Can only be set if `type` is `credit` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_statement_balance: Option<f64>,
    ///Override the `last_statement_issue_date` field, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_statement_issue_date: Option<chrono::NaiveDate>,
    ///Override the `loan_name` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_name: Option<String>,
    ///An object representing the status of the student loan
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_status: Option<StudentLoanStatus>,
    ///Override the `loan_term_months` field with a non-negative whole number. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_term_months: Option<i64>,
    ///Override the `maturity_date` field, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maturity_date: Option<chrono::NaiveDate>,
    ///Override the `minimum_payment_amount` field. Can only be set if `type` is `credit`, `student`, or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_payment_amount: Option<f64>,
    ///Override the `next_payment_amount` field. Can only be set if `type` is `loan` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_amount: Option<f64>,
    ///Override the `next_payment_due_date` field, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `loan` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment_due_date: Option<chrono::NaiveDate>,
    ///The interest rate on the loan as a percentage, between 0 and 100. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nominal_apr: Option<f64>,
    ///The date on which the loan was initially lent, in [ISO 8601](https://wikipedia.org/wiki/ISO_8601) (YYYY-MM-DD) format. Can only be set if `type` is `student` or `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origination_date: Option<chrono::NaiveDate>,
    ///Override the `origination_principal_amount` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origination_principal_amount: Option<f64>,
    ///Override the `past_due_amount` field. Can only be set if `type` is `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub past_due_amount: Option<f64>,
    ///Override the `payment_count` field with a non-negative whole number. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_count: Option<i64>,
    ///Override the `payment_frequency` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_frequency: Option<String>,
    ///Override the `payment_reference_number` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payment_reference_number: Option<String>,
    ///Override the `payoff_amount` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payoff_amount: Option<f64>,
    ///The original loan principal. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal: Option<f64>,
    ///Override the `principal_balance` field. Can only be set if `type` is `loan` or `line_of_credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub principal_balance: Option<f64>,
    ///Information about the student's eligibility in the Public Service Loan Forgiveness program. This is only returned if the institution is FedLoan (`ins_116527`). Since FedLoan no longer services student loans, this field is no longer returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pslf_status: Option<PslfStatus>,
    ///The purchase APR percentage value, between 0 and 100. For simplicity, this is the only interest rate used to calculate interest charges. Can only be set if `type` is `credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_apr: Option<f64>,
    ///Student loan repayment information used to configure Sandbox test data for the Liabilities product
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repayment_model: Option<StudentLoanRepaymentModel>,
    ///Override the `repayment_plan.description` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repayment_plan_description: Option<String>,
    ///Override the `repayment_plan.type` field. Can only be set if `type` is `student`. Possible values are: `"extended graduated"`, `"extended standard"`, `"graduated"`, `"income-contingent repayment"`, `"income-based repayment"`, `"income-sensitive repayment"`, `"interest only"`, `"other"`, `"pay as you earn"`, `"revised pay as you earn"`, `"standard"`, or `"saving on a valuable education"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repayment_plan_type: Option<String>,
    ///Override the `sequence_number` field. Can only be set if `type` is `student`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sequence_number: Option<f64>,
    ///Data about the components comprising an address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servicer_address: Option<AddressDataOverride>,
    ///The special APR percentage value, between 0 and 100. Can only be set if `type` is `credit`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_apr: Option<f64>,
    ///The type of the liability object: `credit` for a credit card, `student` for a student loan, `loan` for a closed-end loan, or `line_of_credit` for a line of credit. Mortgages are not currently supported in the custom Sandbox.
    #[serde(rename = "type")]
    pub type_: String,
    ///Override the `ytd_interest_paid` field. Can only be set if `type` is `loan`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ytd_interest_paid: Option<f64>,
}
impl std::fmt::Display for LiabilityOverride {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
