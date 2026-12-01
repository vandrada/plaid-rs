use serde::{Serialize, Deserialize};
use super::{CreditFilter, DepositoryFilter, InvestmentFilter, LoanFilter};
///The `account_filters` specified in the original call to `/link/token/create`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountFiltersResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit: Option<CreditFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depository: Option<DepositoryFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub investment: Option<InvestmentFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan: Option<LoanFilter>,
}
impl std::fmt::Display for AccountFiltersResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
