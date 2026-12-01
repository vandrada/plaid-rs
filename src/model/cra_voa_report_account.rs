use serde::{Serialize, Deserialize};
use super::{
    AccountSubtype, AccountType, BaseReportInvestments, ConsumerDispute,
    CraVoaReportAccountBalances, CraVoaReportTransactionsInsights, Owner, OwnershipType,
};
///VOA Report information about an account.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraVoaReportAccount {
    /**Plaid's unique identifier for the account. This value will not change unless Plaid can't reconcile the account with the data returned by the financial institution. This may occur, for example, when the name of the account changes. If this happens a new `account_id` will be assigned to the account.

If an account with a specific `account_id` disappears instead of changing, the account is likely closed. Closed accounts are not returned by the Plaid API.

Like all Plaid identifiers, the `account_id` is case sensitive.*/
    pub account_id: String,
    ///VOA Report information about an account's balances.
    pub balances: CraVoaReportAccountBalances,
    ///The information about previously submitted valid dispute statements by the consumer
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumer_disputes: Vec<ConsumerDispute>,
    ///The duration of transaction history available within this report for this Item, typically defined as the time since the date of the earliest transaction in that account.
    pub days_available: f64,
    ///A set of fields describing the investments data on an account. Its arrays may be empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub investments: Option<BaseReportInvestments>,
    ///The last 2-4 alphanumeric characters of an account's official account number. Note that the mask may be non-unique between an Item's accounts, and it may also not match the mask that the bank displays to the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///The name of the account, either assigned by the user or by the financial institution itself.
    pub name: String,
    ///The official name of the account as given by the financial institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///Data returned by the financial institution about the account owner or owners.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<Owner>,
    /**How an asset is owned.

`association`: Ownership by a corporation, partnership, or unincorporated association, including for-profit and not-for-profit organizations.

`individual`: Ownership by an individual.

`joint`: Joint ownership by multiple parties.

`trust`: Ownership by a revocable or irrevocable trust.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ownership_type: Option<OwnershipType>,
    ///See the [Account type schema](https://plaid.com/docs/api/accounts/#account-type-schema) for a full listing of account types and corresponding subtypes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtype: Option<AccountSubtype>,
    ///Transaction data associated with the account.
    pub transactions_insights: CraVoaReportTransactionsInsights,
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
impl std::fmt::Display for CraVoaReportAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
