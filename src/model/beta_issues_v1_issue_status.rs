use serde::{Serialize, Deserialize};
///The customer-facing resolution state of an issue.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueStatus {
    #[serde(rename = "USER_ACTION_REQUIRED")]
    UserActionRequired,
    #[serde(rename = "BACKLOGGED")]
    Backlogged,
    #[serde(rename = "LIKELY_TO_BE_PRIORITIZED")]
    LikelyToBePrioritized,
    #[serde(rename = "IN_PROGRESS")]
    InProgress,
    #[serde(rename = "RESOLVED")]
    Resolved,
    #[serde(rename = "PENDING_NOTIFICATION")]
    PendingNotification,
    #[serde(rename = "DATA_PARTNER_NOTIFIED")]
    DataPartnerNotified,
    #[serde(rename = "DATA_PARTNER_FIX_IN_PROGRESS")]
    DataPartnerFixInProgress,
}
