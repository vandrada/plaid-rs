use serde::{Serialize, Deserialize};
use super::{InvestmentsAuth401KContributionDetails, InvestmentsAuth401KFeeDetails};
///Additional account fee and contribution information for 401k type accounts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InvestmentsAuthAccountDetails401K {
    ///The ID of the 401k account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    ///Object containing information on contribution transactions for the 401k account. Note that the sum fields in this object represent the total of absolute contribution values.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contribution_details: Option<InvestmentsAuth401KContributionDetails>,
    ///Object containing information on account fee transactions for the 401k account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_details: Option<InvestmentsAuth401KFeeDetails>,
}
impl std::fmt::Display for InvestmentsAuthAccountDetails401K {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
