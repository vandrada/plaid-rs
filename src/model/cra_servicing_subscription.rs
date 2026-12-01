use serde::{Serialize, Deserialize};
use super::{CraReportScope, CraSubscriptionCadence, CraSubscriptionProductConfig};
///A single CRA servicing subscription.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraServicingSubscription {
    ///The cadence at which products are generated and webhooks are fired. Required when `scope` is `CLIENT_USER`; must be null or omitted when `scope` is `PLAID_NETWORK`. If the Qualify product is requested, cadence must be null or omitted, because Qualify's generation cadence is controlled by Plaid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cadence: Option<CraSubscriptionCadence>,
    ///The products this subscription covers, each with the options it is configured with.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub products: Vec<CraSubscriptionProductConfig>,
    pub scope: CraReportScope,
    ///A CRA servicing subscription identifier, in the format `cra-sub-<environment>-<uuid>`.
    pub subscription_id: String,
    ///A unique user identifier, created by `/user/create`. Integrations that began using `/user/create` after December 10, 2025 use this field to identify a user instead of the `user_token`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
    pub user_id: String,
    ///The webhook URL Plaid sends report-update notifications to for this subscription, or null if none is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}
impl std::fmt::Display for CraServicingSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
