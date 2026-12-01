use serde::{Serialize, Deserialize};
///Determines whose items are used. `PLAID_NETWORK` (default) uses the Plaid Network view of the user's profile. `CLIENT_USER` uses only the items linked by this client.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraReportScope {
    #[serde(rename = "PLAID_NETWORK")]
    PlaidNetwork,
    #[serde(rename = "CLIENT_USER")]
    ClientUser,
}
