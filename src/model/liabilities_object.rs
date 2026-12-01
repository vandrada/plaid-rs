use serde::{Serialize, Deserialize};
use super::{
    CreditCardLiability, LineOfCreditLiability, LoanLiability, MortgageLiability,
    StudentLoan,
};
///An object containing liability accounts
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LiabilitiesObject {
    ///The credit accounts returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<Vec<CreditCardLiability>>,
    ///The line of credit accounts returned. This field is omitted when using plaid-python earlier than 13.0.0 or plaid-ruby earlier than 50.0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_of_credit: Option<Vec<LineOfCreditLiability>>,
    ///The closed-end loan accounts returned. This field is omitted when using plaid-python earlier than 13.0.0 or plaid-ruby earlier than 50.0.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan: Option<Vec<LoanLiability>>,
    ///The mortgage accounts returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mortgage: Option<Vec<MortgageLiability>>,
    ///The student loan accounts returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub student: Option<Vec<StudentLoan>>,
}
impl std::fmt::Display for LiabilitiesObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
