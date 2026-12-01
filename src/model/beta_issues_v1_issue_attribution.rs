use serde::{Serialize, Deserialize};
///The party responsible for resolving an issue.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueAttribution {
    #[serde(rename = "USER")]
    User,
    #[serde(rename = "PLAID")]
    Plaid,
    #[serde(rename = "DATA_PARTNER")]
    DataPartner,
}
