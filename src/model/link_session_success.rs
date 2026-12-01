use serde::{Serialize, Deserialize};
use super::LinkSessionSuccessMetadata;
///An object representing an [onSuccess](https://plaid.com/docs/link/web/#onsuccess) callback from Link. This field is returned only for legacy integrations and is deprecated in favor of [`results.item_add_results`](https://plaid.com/docs/api/link/#link-token-get-response-link-sessions-results-item-add-results) which can support multiple public tokens in a single Link session, for flows such as multi-Item Link. If you are receiving `on_success`, contact your account manager to migrate to `results.item_add_results` instead.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LinkSessionSuccess {
    ///Displayed once a user has successfully linked their Item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<LinkSessionSuccessMetadata>,
    ///Displayed once a user has successfully linked their Item.
    pub public_token: String,
}
impl std::fmt::Display for LinkSessionSuccess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{}", serde_json::to_string(self).unwrap())
    }
}
