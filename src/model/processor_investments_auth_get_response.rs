use serde::{Serialize, Deserialize};
use super::{
    AccountBase, Holding, InvestmentsAuthAccountDetails401K, InvestmentsAuthDataSources,
    InvestmentsAuthGetNumbers, InvestmentsAuthOwner, Security,
};
///ProcessorInvestmentsAuthGetResponse defines the response schema for `/processor/investments/auth/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessorInvestmentsAuthGetResponse {
    ///A single account at a financial institution.
    pub account: AccountBase,
    ///Additional information for accounts of 401k subtype.
    #[serde(rename = "account_details_401k")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_details401_k: Option<Vec<InvestmentsAuthAccountDetails401K>>,
    ///Object with metadata pertaining to the source of data for the account numbers, owners, and holdings that are returned.
    pub data_sources: InvestmentsAuthDataSources,
    ///The holdings belonging to the investment account. Details of the securities in the holdings are provided in the `securities` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holdings: Vec<Holding>,
    ///When true, this field indicates that the Item's portfolio was manually created with the Investments Fallback flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_investments_fallback_item: Option<bool>,
    ///Identifying information for transferring holdings to an investment account.
    pub numbers: InvestmentsAuthGetNumbers,
    ///Information about the account owners for the account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<InvestmentsAuthOwner>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Objects describing the securities held in the account.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securities: Vec<Security>,
}
impl std::fmt::Display for ProcessorInvestmentsAuthGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
