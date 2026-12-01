use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::link_token_get`].

On request success, this will return a [`LinkTokenGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkTokenGetRequest {
    pub link_token: String,
}
impl FluentRequest<'_, LinkTokenGetRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, LinkTokenGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::LinkTokenGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/link/token/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "link_token" : self.params.link_token }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get Link Token

The `/link/token/get` endpoint gets information about a Link session, including all callbacks fired during the session along with their metadata, including the public token. This endpoint is used with Link flows that don't provide a public token via frontend callbacks, such as the [Hosted Link flow](https://plaid.com/docs/link/hosted-link/) and the [Multi-Item Link flow](https://plaid.com/docs/link/multi-item-link/). It also can be useful for debugging purposes.

By default, this endpoint will only return complete event data for Hosted Link sessions. To use `/link/token/get` to retrieve event data for non-Hosted-Link sessions, contact your account manager to request that your account be enabled for Link events. If you do not have an account manager, you can submit this request via a support ticket. Enablement for Link events will also cause you to receive additional webhooks related to Link events, such as the `SESSION_FINISHED` and `EVENTS` webhook.

When called with a delegated OAuth access token, this endpoint returns a reduced view of the session for the delegate. Only `link_token`, `created_at`, `expiration`, and each session's `link_session_id`, `started_at`, `finished_at`, and `results.item_add_results[].public_token` are populated; `public_token` holds the delegate's own `delegated-public-` token, never the customer's public token. All other fields are withheld and carry no information about the session: arrays such as `metadata.initial_products` and `item_add_results[].accounts` are empty, fields such as `metadata.webhook` and `item_add_results[].institution` are `null`, and `user_id`, `events`, `on_success`, `on_exit`, and `exit` are omitted. A delegated public token can be retrieved for 30 minutes after it is created. Item adds whose delegated public token is no longer available are omitted from `item_add_results`, and if none remain the request fails with `INVALID_LINK_TOKEN`; start a new Link session to continue.

See endpoint docs at <https://plaid.com/docs/api/link/#linktokenget>.*/
    pub fn link_token_get(
        &self,
        link_token: &str,
    ) -> FluentRequest<'_, LinkTokenGetRequest> {
        FluentRequest {
            client: self,
            params: LinkTokenGetRequest {
                link_token: link_token.to_owned(),
            },
        }
    }
}
