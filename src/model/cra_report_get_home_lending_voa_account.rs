use serde::{Serialize, Deserialize};
use super::{
    AccountSubtype, AccountType, CraReportGetAccountIdentityMatch,
    CraReportGetHomeLendingVoaAccountAttributes,
    CraReportGetHomeLendingVoaAccountBalances,
    CraReportGetHomeLendingVoaAccountHistoricalBalance,
    CraReportGetHomeLendingVoaAccountMetadata, CraReportGetHomeLendingVoaTransaction,
    Owner, OwnershipType,
};
///Account data included in a Home Lending VOA report. Fields not supported by the selected report format are omitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetHomeLendingVoaAccount {
    /**Plaid's unique identifier for the account. This value will not change unless Plaid can't reconcile the account with the data returned by the financial institution. This may occur, for example, when the name of the account changes. If this happens a new `account_id` will be assigned to the account.

Like all Plaid identifiers, the `account_id` is case sensitive.*/
    pub account_id: String,
    ///Attributes derived for an account. May be `null` if attributes were not available.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<CraReportGetHomeLendingVoaAccountAttributes>,
    ///Balance data for an account in a Home Lending VOA report. Omitted in the Employment Refresh format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub balances: Option<CraReportGetHomeLendingVoaAccountBalances>,
    ///The number of days of transaction history available for the account, typically the time since the date of its earliest transaction. `null` in the VOA format if unavailable and omitted in the Employment Refresh format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_available: Option<i64>,
    ///Calculated daily historical balances for the account. Empty in the Employment Refresh format and when the VOA format has no historical balances.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub historical_balances: Vec<CraReportGetHomeLendingVoaAccountHistoricalBalance>,
    ///Identity match scores for the account. Omitted in the Employment Refresh format, when identity matching was not requested, or when the account could not be scored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_match: Option<CraReportGetAccountIdentityMatch>,
    ///The last 2-4 alphanumeric characters of an account's official account number. The mask may be non-unique between an Item's accounts and may not match the mask displayed by the financial institution. Omitted in the Employment Refresh format and `null` in the VOA format if unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    ///Metadata about the financial institution data available for an account in a Home Lending VOA report. Omitted in the Employment Refresh format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<CraReportGetHomeLendingVoaAccountMetadata>,
    ///The name of the account, either assigned by the user or by the financial institution itself.
    pub name: String,
    ///The official name of the account as given by the financial institution.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    ///Data returned by the financial institution about the account owner or owners. Multiple owners on a single account are represented in the same `owner` object, not in multiple owner objects within the array. Empty in the Employment Refresh format and when the VOA format has no owner data.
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
    ///The transaction history of the account. Some transactions may have their details masked in accordance with the FCRA; these have a `credit_category` of `MASKED_TRANSACTION_CATEGORY`. Employment Refresh contains only deposits and omits VOA-only fields.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transactions: Vec<CraReportGetHomeLendingVoaTransaction>,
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
impl std::fmt::Display for CraReportGetHomeLendingVoaAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
