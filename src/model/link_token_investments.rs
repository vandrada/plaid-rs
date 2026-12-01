use serde::{Serialize, Deserialize};
///Configuration parameters for the Investments product
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkTokenInvestments {
    ///If `true`, allow users to manually enter Investments account and holdings information. Defaults to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_manual_entry: Option<bool>,
    ///If `true`, allow self-custody crypto wallets to be added without requiring signature verification. Defaults to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_unverified_crypto_wallets: Option<bool>,
    ///If `true`, only a 30-day initial history of investment transactions is pulled synchronously before the Link session completes, with the full history being pulled asynchronously after Link. When the full history is available, an `INVESTMENTS_TRANSACTIONS: HISTORICAL_UPDATE` webhook will be sent. If `false`, Link pulls the full history before the session completes. Only applies when `investments` is initialized in the `products` array. This field is configurable only for clients created before November 30, 2026, and will default to `false` if omitted. For newer clients created on or after that date, this field is ignored and is automatically `true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub async_update: Option<bool>,
}
impl std::fmt::Display for LinkTokenInvestments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
