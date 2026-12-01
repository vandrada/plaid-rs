use serde::{Serialize, Deserialize};
use super::{AccountBase, InvestmentAccountBalance};
///A single account at a financial institution, with additional investment-specific balance information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentAccount {
    ///A single account at a financial institution.
    #[serde(flatten)]
    pub account_base: AccountBase,
    ///A set of fields describing the balance for an account, including margin loan information for investment accounts.
    pub balances: InvestmentAccountBalance,
    ///The last 2-4 alphanumeric characters of either the account's displayed mask or the account's official account number. Note that the mask may be non-unique between an Item's accounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The name of the account, either assigned by the user or by the financial institution itself
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    ///The official name of the account as given by the financial institution
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///The account holder name that was used for micro-deposit and/or database verification. Only returned for Auth Items created via micro-deposit or database verification. This name was manually-entered by the user during Link, unless it was otherwise provided via the `user.legal_name` request field in `/link/token/create` for the Link session that created the Item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification_name: Option<String>,
}
impl std::fmt::Display for InvestmentAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
impl std::ops::Deref for InvestmentAccount {
    type Target = AccountBase;
    fn deref(&self) -> &Self::Target {
        &self.account_base
    }
}
impl std::ops::DerefMut for InvestmentAccount {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.account_base
    }
}
