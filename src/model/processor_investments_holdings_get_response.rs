use serde::{Serialize, Deserialize};
use super::{Holding, InvestmentAccount, Security};
///ProcessorInvestmentsHoldingsGetResponse defines the response schema for `/processor/investments/holdings/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorInvestmentsHoldingsGetResponse {
    ///A single account at a financial institution, with additional investment-specific balance information.
    pub account: InvestmentAccount,
    ///The holdings belonging to investment accounts associated with the Item. Details of the securities in the holdings are provided in the `securities` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holdings: Vec<Holding>,
    ///When true, this field indicates that the Item's portfolio was manually created with the Investments Fallback flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_investments_fallback_item: Option<bool>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    ///Objects describing the securities held in the account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securities: Vec<Security>,
}
impl std::fmt::Display for ProcessorInvestmentsHoldingsGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
