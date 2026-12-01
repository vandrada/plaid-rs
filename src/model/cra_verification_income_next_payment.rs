use serde::{Serialize, Deserialize};
///Metadata of the income stream's next payment.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeNextPayment {
    ///The expected date of the income stream's next payment. The date will be returned in an ISO 8601 format (YYYY-MM-DD).
    pub date: chrono::NaiveDate,
}
impl std::fmt::Display for CraVerificationIncomeNextPayment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
