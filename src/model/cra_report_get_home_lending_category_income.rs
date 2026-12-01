use serde::{Serialize, Deserialize};
use super::{CraCurrentModeledIncome, CraIncomeCategory};
///Modeled current income for a single income category.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CraReportGetHomeLendingCategoryIncome {
    ///Modeled estimate of current income based on recently observed income transactions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<CraCurrentModeledIncome>,
    /**The income category for a given stream. The streams returned in the response will be filtered based on these primary and secondary income categories.

See the [Income V2 Category Taxonomy](https://plaid.com/documents/income-v2-category-taxonomy.csv) for a full list of income categories.*/
    pub income_category: CraIncomeCategory,
}
impl std::fmt::Display for CraReportGetHomeLendingCategoryIncome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
