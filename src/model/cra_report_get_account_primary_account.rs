use serde::{Serialize, Deserialize};
///Plaid's prediction of whether the account is the user's primary account. `null` if the account could not be scored or if scoring is not supported by the product.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetAccountPrimaryAccount {
    ///Whether the account is predicted to be a primary account. Only one account per account type across the user's Items will have a value of `true`.
    pub is_primary: bool,
    ///Value ranging from 0-1. The higher the score, the more confident Plaid is that the account is the primary account.
    pub score: f64,
}
impl std::fmt::Display for CraReportGetAccountPrimaryAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
