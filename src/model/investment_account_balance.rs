use serde::{Serialize, Deserialize};
use super::AccountBalance;
///A set of fields describing the balance for an account, including margin loan information for investment accounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InvestmentAccountBalance {
    ///A set of fields describing the balance for an account. For real-time values, use `/accounts/balance/get` or `/signal/evaluate` (with a Balance-only ruleset), which are fetched live from the institution at request time. Values returned by other endpoints may be cached, or adjusted by Plaid to reflect transaction activity received since the last refresh.
    #[serde(flatten)]
    pub account_balance: AccountBalance,
    /**The total amount of borrowed funds in the account, as determined by the financial institution.
For investment-type accounts, the margin balance is the total value of borrowed assets in the account, as presented by the institution.
This is commonly referred to as margin or a loan.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin_loan_amount: Option<f64>,
}
impl std::fmt::Display for InvestmentAccountBalance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
impl std::ops::Deref for InvestmentAccountBalance {
    type Target = AccountBalance;
    fn deref(&self) -> &Self::Target {
        &self.account_balance
    }
}
impl std::ops::DerefMut for InvestmentAccountBalance {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.account_balance
    }
}
