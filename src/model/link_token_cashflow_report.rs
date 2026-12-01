use serde::{Serialize, Deserialize};
///Configuration parameters for the Cashflow Report product. Currently in closed beta.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkTokenCashflowReport {
    ///Number of days of transaction history to request in the Cashflow Report product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_requested: Option<i64>,
}
impl std::fmt::Display for LinkTokenCashflowReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
