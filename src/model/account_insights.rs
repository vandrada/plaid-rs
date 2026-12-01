use serde::{Serialize, Deserialize};
use super::{AffordabilityInsights, RiskIndicators};
///This is a container object for all lending-related insights. This field will be returned only for European customers.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountInsights {
    ///Affordability insights focus on providing signal on the ability of a borrower to repay their loan without experiencing financial strain. It provides insights on factors such as a user's monthly income and expenses, disposable income, average expenditure, etc., helping lenders gauge the level of affordability of a borrower.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub affordability: Option<AffordabilityInsights>,
    ///Risk indicators focus on providing signal on the possibility of a borrower defaulting on their loan repayments by providing data points related to its payment behavior, debt, and other relevant financial information, helping lenders gauge the level of risk involved in a certain operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<RiskIndicators>,
}
impl std::fmt::Display for AccountInsights {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
