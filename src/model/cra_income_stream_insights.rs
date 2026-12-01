use serde::{Serialize, Deserialize};
use super::{
    CraBankIncomeIncomeProvider, CraBankIncomeStatus, CraIncomeCategory,
    CraIncomeNextPayment, CreditBankIncomePayFrequency,
};
///Modeled insights for a given income stream.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraIncomeStreamInsights {
    /**The income category for a given stream. The streams returned in the response will be filtered based on these primary and secondary income categories.

See the [Income V2 Category Taxonomy](https://plaid.com/documents/income-v2-category-taxonomy.csv) for a full list of income categories.*/
    pub income_category: CraIncomeCategory,
    ///The object containing data about the income provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_provider: Option<CraBankIncomeIncomeProvider>,
    ///Metadata of the income stream's next payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment: Option<CraIncomeNextPayment>,
    ///The income pay frequency.
    pub pay_frequency: CreditBankIncomePayFrequency,
    /**The status of the income sources.

`ACTIVE`: The income source is active.

`INACTIVE`: The income source is inactive.

`UNKNOWN`: The income source status is unknown.*/
    pub status: CraBankIncomeStatus,
}
impl std::fmt::Display for CraIncomeStreamInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
