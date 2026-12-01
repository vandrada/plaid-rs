use serde::{Serialize, Deserialize};
use super::{
    AccountSubtype, AccountType, BaseReportAccountMetadata, BaseReportHistoricalBalance,
    BaseReportInvestments, ConsumerDispute, CraReportGetBaseReportAccountAttributes,
    CraReportGetBaseReportAccountBalances, CraReportGetBaseReportAccountIdentityMatch,
    CraReportGetBaseReportAccountInsights, CraReportGetBaseReportTransaction, Owner,
    OwnershipType,
};
///An account included in a Base Report returned by `/cra/report/get`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetBaseReportAccount {
    /**Plaid's unique identifier for the account. This value will not change unless Plaid can't reconcile the account with the data returned by the financial institution. This may occur, for example, when the name of the account changes. If this happens a new `account_id` will be assigned to the account.

Like all Plaid identifiers, the `account_id` is case sensitive.*/
    pub account_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_insights: Option<CraReportGetBaseReportAccountInsights>,
    ///Attributes derived from the account's transaction-level data. May be `null` if attributes were not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<CraReportGetBaseReportAccountAttributes>,
    ///The balances of an account in a Base Report.
    pub balances: CraReportGetBaseReportAccountBalances,
    ///The valid dispute statements previously submitted by the consumer for this account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consumer_disputes: Vec<ConsumerDispute>,
    ///The number of days of transaction history available for the account, typically the time since the date of its earliest transaction.
    pub days_available: i64,
    ///The calculated daily historical balances of the account. Omitted for `investment` accounts or when historical balances could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub historical_balances: Option<Vec<BaseReportHistoricalBalance>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holder_category: Option<serde_json::Value>,
    ///Scores for how closely the user's identity, as provided via `/user/create` or `/user/update`, matches the account owner information reported by the financial institution. Only present if the report was created with `include_identity_match` set to `true`, and omitted for accounts that were not scored. Within each score object, `score` is `null` when either the user or the financial institution did not provide that field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_match: Option<CraReportGetBaseReportAccountIdentityMatch>,
    ///This field contains investment data only for investment accounts when `include_investments` in `/cra/report/create` or `cra_report_parameter.include_investments` in `/link/token/create` is set to `true`. This field may be omitted if recent investment data was unavailable at report generation. The account remains in the report when this field is omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub investments: Option<BaseReportInvestments>,
    ///The last 2-4 alphanumeric characters of an account's official account number. Note that the mask may be non-unique between an Item's accounts, and it may also not match the mask that the bank displays to the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///Metadata about the extracted account.
    pub metadata: BaseReportAccountMetadata,
    ///The name of the account, either assigned by the user or by the financial institution itself.
    pub name: String,
    ///The official name of the account as given by the financial institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///Data returned by the financial institution about the account owner or owners. Multiple owners on a single account are represented in the same `owner` object, not in multiple owner objects within the array. Empty if no owners are found.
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
    ///The transaction history of the account. Some transactions may have their details masked in accordance with the FCRA; these have a `credit_category` of `MASKED_TRANSACTION_CATEGORY`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<CraReportGetBaseReportTransaction>,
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
impl std::fmt::Display for CraReportGetBaseReportAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
