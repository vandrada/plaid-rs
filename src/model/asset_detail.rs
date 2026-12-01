use serde::{Serialize, Deserialize};
use super::AssetType;
///Details about an asset. In CRA reports, holdings-derived balances, `AssetRetirementIndicator`, and `AssetEmployerSponsoredIndicator` may be omitted when recent investment data was unavailable at report generation. The account's current and available balances remain included.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetDetail {
    ///A unique alphanumeric string identifying an asset.
    #[serde(rename = "AssetAccountIdentifier")]
    pub asset_account_identifier: String,
    ///Account Report As of Date / Create Date. Format YYYY-MM-DD
    #[serde(rename = "AssetAsOfDate")]
    pub asset_as_of_date: String,
    ///Asset Account Available Balance.
    #[serde(rename = "AssetAvailableBalanceAmount")]
    pub asset_available_balance_amount: f64,
    ///amount available for cash withdrawal
    #[serde(rename = "AssetAvailableCashBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_available_cash_balance_amount: Option<f64>,
    ///Total market value of all bonds held (non-restricted, vested)
    #[serde(rename = "AssetBondsBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_bonds_balance_amount: Option<f64>,
    ///cash balance of the account
    #[serde(rename = "AssetCashBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_cash_balance_amount: Option<f64>,
    ///Total balance of all cryptocurrency held (non-restricted, vested)
    #[serde(rename = "AssetCryptoBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_crypto_balance_amount: Option<f64>,
    ///Asset Account Current Balance.
    #[serde(rename = "AssetCurrentBalanceAmount")]
    pub asset_current_balance_amount: f64,
    ///The number of days requested from the Financial Institution. Example: When looking for 3 months of data from the FI, pass in 90 days.
    #[serde(rename = "AssetDaysRequestedCount")]
    pub asset_days_requested_count: i64,
    ///A text description that further defines the Asset. This could be used to describe the shares associated with the stocks, bonds or mutual funds, retirement funds or business owned that the borrower has disclosed (named) as an asset.
    #[serde(rename = "AssetDescription")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_description: Option<String>,
    ///Whether the account is employer sponsored retirement account or not (e.g., 401K, 403b, 457, thrift savings plan)
    #[serde(rename = "AssetEmployerSponsoredIndicator")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_employer_sponsored_indicator: Option<String>,
    ///Total market value of holdings (non-restricted, vested, not crypto, not other, not cash) Note: Any employer stock plan balance must be excluded from the total account balance (identification is 'stock plan')
    #[serde(rename = "AssetHoldingBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_balance_amount: Option<f64>,
    ///HoldingsBalance net MarginAmount
    #[serde(rename = "AssetHoldingBalanceNetMarginAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_holding_balance_net_margin_amount: Option<f64>,
    ///loan balance (amount owed by account owner)
    #[serde(rename = "AssetMarginAmountBalance")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_margin_amount_balance: Option<f64>,
    ///Total balance of all other holding types (non-restricted, vested)
    #[serde(rename = "AssetOtherBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_other_balance_amount: Option<f64>,
    ///Ownership type of the asset account.
    #[serde(rename = "AssetOwnershipType")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_ownership_type: Option<String>,
    ///Whether or not the account is a retirement account (e.g., 401K, 403b, 457, thrift savings plans, traditional and Roth, IRAs, SEP-IRA, SIMPLE-IRA, KEOGH, state retirement savings plans, other independent and IRS-qualified employer retirement plans)
    #[serde(rename = "AssetRetirementIndicator")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_retirement_indicator: Option<String>,
    ///Total market value of all stocks held (non-restricted, vested, not employer sponsored stock plan)
    #[serde(rename = "AssetStocksBalanceAmount")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_stocks_balance_amount: Option<f64>,
    ///A value from a MISMO prescribed list that specifies financial assets in a mortgage loan transaction. Assets may be either liquid or fixed and are associated with a corresponding asset amount.
    #[serde(rename = "AssetType")]
    pub asset_type: AssetType,
    ///Additional Asset Description. Some examples are Investment Tax-Deferred, Loan, 401K, 403B, Checking, Money Market, Credit Card, ROTH, 529, Biller, ROLLOVER, CD, Savings, Investment Taxable, IRA, Mortgage, Line Of Credit.
    #[serde(rename = "AssetTypeAdditionalDescription")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_type_additional_description: Option<String>,
    ///A vendor created unique Identifier.
    #[serde(rename = "AssetUniqueIdentifier")]
    pub asset_unique_identifier: String,
}
impl std::fmt::Display for AssetDetail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
