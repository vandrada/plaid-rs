use serde::{Serialize, Deserialize};
///The type of identifier supplied to `/beta/issues/v1/match`.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1MatchIdentifierType {
    #[serde(rename = "ITEM_ID")]
    ItemId,
    #[serde(rename = "REQUEST_ID")]
    RequestId,
    #[serde(rename = "LINK_SESSION_ID")]
    LinkSessionId,
    #[serde(rename = "ACCOUNT_ID")]
    AccountId,
}
