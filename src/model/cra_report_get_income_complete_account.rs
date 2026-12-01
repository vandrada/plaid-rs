use serde::{Serialize, Deserialize};
use super::{
    AccountSubtype, AccountType, ConsumerDispute, CraReportGetAccountIdentityMatch,
    CraReportGetAccountPrimaryAccount, Owner,
};
///An account used to generate `cra_income_complete`, with its owners, identity match scores, primary account prediction, and the consumer's dispute statements for it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetIncomeCompleteAccount {
    /**Plaid's unique identifier for the account. This value will not change unless Plaid can't reconcile the account with the data returned by the financial institution. If this happens a new `account_id` will be assigned to the account.

Like all Plaid identifiers, the `account_id` is case sensitive.*/
    pub account_id: String,
    ///The valid dispute statements previously submitted by the consumer for this account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumer_disputes: Vec<ConsumerDispute>,
    ///Scores for how closely the user's identity, as provided via `/user/create` or `/user/update`, matches the account owner information reported by the financial institution. `null` if the account was not scored or if identity matching is not supported by the product. Within each score object, `score` is `null` when either the user or the financial institution did not provide that field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_match: Option<CraReportGetAccountIdentityMatch>,
    ///The last 2-4 alphanumeric characters of an account's official account number. Note that the mask may be non-unique between an Item's accounts, and it may also not match the mask that the bank displays to the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The name of the account, either assigned by the user or by the financial institution itself.
    pub name: String,
    ///The official name of the account as given by the financial institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///Data returned by the financial institution about the account owner or owners. Multiple owners on a single account will be represented in the same `owner` object, not in multiple owner objects within the array. Empty if no owners are found, or if data is not supported by the product and/or scope.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<Owner>,
    ///Plaid's prediction of whether the account is the user's primary account. `null` if the account could not be scored or if scoring is not supported by the product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_account: Option<CraReportGetAccountPrimaryAccount>,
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
impl std::fmt::Display for CraReportGetIncomeCompleteAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
