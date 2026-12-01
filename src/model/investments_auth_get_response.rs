use serde::{Serialize, Deserialize};
use super::{
    Holding, InvestmentAccount, InvestmentsAuthAccountDetails401K,
    InvestmentsAuthDataSources, InvestmentsAuthGetNumbers, InvestmentsAuthOwner, Item,
    Security,
};
///InvestmentsAuthGetResponse defines the response schema for `/investments/auth/get`
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvestmentsAuthGetResponse {
    ///Additional information for accounts of 401k subtype.
    #[serde(rename = "account_details_401k")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_details401_k: Option<Vec<InvestmentsAuthAccountDetails401K>>,
    ///The accounts for which data is being retrieved
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<InvestmentAccount>,
    ///Object with metadata pertaining to the source of data for the account numbers, owners, and holdings that are returned.
    pub data_sources: InvestmentsAuthDataSources,
    ///The holdings belonging to investment accounts associated with the Item. Details of the securities in the holdings are provided in the `securities` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub holdings: Vec<Holding>,
    ///Metadata about the Item.
    pub item: Item,
    ///Identifying information for transferring holdings to an investment account.
    pub numbers: InvestmentsAuthGetNumbers,
    ///Information about the account owners for the accounts associated with the Item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<InvestmentsAuthOwner>,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
    ///Objects describing the securities held in the accounts associated with the Item.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub securities: Vec<Security>,
}
impl std::fmt::Display for InvestmentsAuthGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
