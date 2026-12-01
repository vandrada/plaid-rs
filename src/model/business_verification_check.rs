use serde::{Serialize, Deserialize};
use super::{
    BusinessAddressMatch, BusinessDetails, BusinessFieldMatchSummary, BusinessTinMatch,
    BusinessVerificationStatusBusinessVerificationCheck,
};
///Results from the business identity verification check, which matches the submitted business information against data provider records. `officers` is one result for all submitted officers, as reported by the data provider. `registered_agent` compares the submitted officer names against the business's registered agent. Both are `no_input` when no officers were submitted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessVerificationCheck {
    ///How the submitted address matched data provider records, and how the provider validated it.
    pub address: BusinessAddressMatch,
    ///The business the data provider matched, and the records it holds for it. When there is no business search result, for example when only industry classification ran, every scalar is `null` and every list is empty. `incorporation_date` is the date the business was incorporated, or `null` when not available.
    pub business_details: BusinessDetails,
    ///Summary of how a specific business field matched against data provider results
    pub name: BusinessFieldMatchSummary,
    ///Summary of how a specific business field matched against data provider results
    pub officers: BusinessFieldMatchSummary,
    ///Summary of how a specific business field matched against data provider results
    pub registered_agent: BusinessFieldMatchSummary,
    ///A score from 0 to 100 indicating confidence in the business identity assessment. `null` when no score is available, including when industry classification succeeds without a business search result.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<i64>,
    ///Status of the business identity verification check
    pub status: BusinessVerificationStatusBusinessVerificationCheck,
    ///How the submitted TIN matched IRS records.
    pub tin: BusinessTinMatch,
    ///Summary of how a specific business field matched against data provider results
    pub website: BusinessFieldMatchSummary,
}
impl std::fmt::Display for BusinessVerificationCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
