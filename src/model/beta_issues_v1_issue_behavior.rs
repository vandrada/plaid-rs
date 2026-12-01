use serde::{Serialize, Deserialize};
///A customer-visible effect of an issue.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum BetaIssuesV1IssueBehavior {
    #[serde(rename = "NEW_CONNECTIONS_CANNOT_BE_ESTABLISHED")]
    NewConnectionsCannotBeEstablished,
    #[serde(rename = "EXISTING_CONNECTIONS_WILL_NOT_RECEIVE_UPDATES")]
    ExistingConnectionsWillNotReceiveUpdates,
    #[serde(rename = "EXISTING_CONNECTIONS_WILL_BE_DISCONNECTED")]
    ExistingConnectionsWillBeDisconnected,
}
