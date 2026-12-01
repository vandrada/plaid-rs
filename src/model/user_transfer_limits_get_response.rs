use serde::{Serialize, Deserialize};
use super::UserGuaranteeLimits;
///UserTransferLimitsGetResponse defines the response schema for `/user/transfer/limits/get`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserTransferLimitsGetResponse {
    ///The user's Guaranteed ACH debit limits. Daily, weekly, and monthly limits are configured ceilings, not remaining capacity. Each rolling limit is `null` when no ceiling is enabled for that window.
    pub guarantee_limits: UserGuaranteeLimits,
    ///A unique identifier for the request, which can be used for troubleshooting. This identifier, like all Plaid identifiers, is case sensitive.
    pub request_id: String,
}
impl std::fmt::Display for UserTransferLimitsGetResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
