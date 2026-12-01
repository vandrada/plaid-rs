use serde::{Serialize, Deserialize};
use super::{
    CraVerificationIncomeCategory, CraVerificationIncomeNextPayment,
    CraVerificationIncomePayFrequency, CraVerificationIncomeProvider,
    CraVerificationIncomeStatus,
};
///Modeled insights for a given income stream.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraVerificationIncomeStreamInsights {
    /**The income category for a given stream. The streams returned in the response will be filtered based on these primary and secondary income categories.

See the [Income V2 Category Taxonomy](https://plaid.com/documents/income-v2-category-taxonomy.csv) for a full list of income categories.*/
    pub income_category: CraVerificationIncomeCategory,
    ///The object containing data about the income provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income_provider: Option<CraVerificationIncomeProvider>,
    ///Metadata of the income stream's next payment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_payment: Option<CraVerificationIncomeNextPayment>,
    /**The income pay frequency.

`WEEKLY`: Weekly pay frequency.

`BIWEEKLY`: Biweekly pay frequency.

`SEMI_MONTHLY`: Semi-monthly pay frequency.

`MONTHLY`: Monthly pay frequency.

`DAILY`: Daily pay frequency.

`UNKNOWN`: Pay frequency is unknown.*/
    pub pay_frequency: CraVerificationIncomePayFrequency,
    /**The status of the income source.

`ACTIVE`: The income source is active.

`INACTIVE`: The income source is inactive.

`UNKNOWN`: The income source status is unknown.*/
    pub status: CraVerificationIncomeStatus,
}
impl std::fmt::Display for CraVerificationIncomeStreamInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
