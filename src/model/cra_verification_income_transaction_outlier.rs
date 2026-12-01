use serde::{Serialize, Deserialize};
///Metadata on whether this income transaction is an outlier.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraVerificationIncomeTransactionOutlier {
    ///The amount that the transaction differs from the stream average transaction amount.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    ///Indicates whether an income transaction amount is unusually high compared to the amounts for that stream.
    pub is_outlier: bool,
}
impl std::fmt::Display for CraVerificationIncomeTransactionOutlier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
