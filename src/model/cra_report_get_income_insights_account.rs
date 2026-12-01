use serde::{Serialize, Deserialize};
use super::{AccountSubtype, AccountType, ConsumerDispute};
///An account used to generate `cra_income_insights`, with the consumer's dispute statements for it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetIncomeInsightsAccount {
    /**Plaid's unique identifier for the account. This value will not change unless Plaid can't reconcile the account with the data returned by the financial institution. If this happens a new `account_id` will be assigned to the account.

Like all Plaid identifiers, the `account_id` is case sensitive.*/
    pub account_id: String,
    ///The valid dispute statements previously submitted by the consumer for this account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumer_disputes: Vec<ConsumerDispute>,
    ///The last 2-4 alphanumeric characters of an account's official account number. Note that the mask may be non-unique between an Item's accounts, and it may also not match the mask that the bank displays to the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The name of the account, either assigned by the user or by the financial institution itself.
    pub name: String,
    ///The official name of the account as given by the financial institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///See the [Account type schema](https://plaid.com/docs/api/accounts/#account-type-schema) for a full listing of account types and corresponding subtypes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtype: Option<AccountSubtype>,
    /**`investment:` Investment account. In API versions 2018-05-22 and earlier, this type is called `brokerage` instead.

`credit:` Credit card

`depository:` Depository account

`loan:` Loan account

`payroll:` Payroll account

`other:` Non-specified account type

See the [Account type schema](https://plaid.com/docs/api/accounts#account-type-schema) for a full listing of account types and corresponding subtypes.*/
    #[serde(rename = "type")]
    pub type_: AccountType,
}
impl std::fmt::Display for CraReportGetIncomeInsightsAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
