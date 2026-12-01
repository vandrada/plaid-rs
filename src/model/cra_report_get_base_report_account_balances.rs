use serde::{Serialize, Deserialize};
use super::CraReportGetBaseReportAverageMonthlyBalance;
///The balances of an account in a Base Report.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetBaseReportAccountBalances {
    /**The amount of funds available to be withdrawn from the account, as determined by the financial institution.

For `credit`-type accounts, the `available` balance typically equals the `limit` less the `current` balance, less any pending outflows plus any pending inflows.

For `depository`-type accounts, the `available` balance typically equals the `current` balance less any pending outflows plus any pending inflows, and does not include the overdraft limit.

For `investment`-type accounts, the `available` balance is the total cash available to withdraw as presented by the institution.

`null` if the institution does not provide an `available` balance. If `current` is `null`, this field is guaranteed not to be `null`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available: Option<f64>,
    ///The average historical balance over the time range of the report. `null` if it could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub average_balance: Option<f64>,
    ///The average historical balance for each calendar month. Empty if it could not be computed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub average_monthly_balances: Vec<CraReportGetBaseReportAverageMonthlyBalance>,
    /**The total amount of funds in or owed by the account.

For `credit`-type accounts, a positive balance indicates the amount owed; a negative amount indicates the lender owing the account holder.

For `loan`-type accounts, the current balance is the principal remaining on the loan.

For `investment`-type accounts, the current balance is the total value of assets as presented by the institution.

If `available` is `null`, this field is guaranteed not to be `null`.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<f64>,
    ///The ISO 4217 currency code of the amount or balance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iso_currency_code: Option<String>,
    /**For `credit`-type accounts, the credit limit.

For `depository`-type accounts, the pre-arranged overdraft limit.

This field is typically only available for `credit`-type accounts.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<f64>,
    ///The average historical balance over the most recent 30 days. `null` if it could not be computed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_recent_thirty_day_average_balance: Option<f64>,
    /**The unofficial currency code associated with the amount or balance. Always `null` if `iso_currency_code` is non-null.
Unofficial currency codes are used for currencies that do not have official ISO currency codes, such as cryptocurrencies and the currencies of certain countries.*/
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unofficial_currency_code: Option<String>,
}
impl std::fmt::Display for CraReportGetBaseReportAccountBalances {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
