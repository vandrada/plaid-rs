use serde::{Serialize, Deserialize};
///The permissible purpose under the FCRA for retrieving this consumer report. Restricted to permissible purposes related to loan servicing only. Required when `report_id` is provided.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraCheckReportPermissiblePurpose {
    #[serde(rename = "ACCOUNT_REVIEW_CREDIT")]
    AccountReviewCredit,
    #[serde(rename = "ACCOUNT_REVIEW_NON_CREDIT")]
    AccountReviewNonCredit,
    #[serde(rename = "WRITTEN_INSTRUCTION_OTHER")]
    WrittenInstructionOther,
    #[serde(rename = "SECONDARY_INVESTOR")]
    SecondaryInvestor,
}
