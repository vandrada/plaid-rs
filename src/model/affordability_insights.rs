use serde::{Serialize, Deserialize};
use super::{ExpenditureInsights, IncomeInsights};
///Affordability insights focus on providing signal on the ability of a borrower to repay their loan without experiencing financial strain. It provides insights on factors such as a user's monthly income and expenses, disposable income, average expenditure, etc., helping lenders gauge the level of affordability of a borrower.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AffordabilityInsights {
    ///Comprehensive analysis of spending patterns, categorizing expenses into essential, non-essential, and other categories.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expenditure: Option<ExpenditureInsights>,
    ///Comprehensive income analysis including total income, income excluding transfers, and inbound transfer amounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income: Option<IncomeInsights>,
}
impl std::fmt::Display for AffordabilityInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
