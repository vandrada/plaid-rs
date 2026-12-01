use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::identity_match_list`].

On request success, this will return a [`IdentityMatchListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityMatchListRequest {
    pub count: Option<i64>,
    pub cursor: Option<String>,
    pub end_time: chrono::DateTime<chrono::Utc>,
    pub start_time: chrono::DateTime<chrono::Utc>,
}
impl FluentRequest<'_, IdentityMatchListRequest> {
    ///Set the value of the count field.
    pub fn count(mut self, count: i64) -> Self {
        self.params.count = Some(count);
        self
    }
    ///Set the value of the cursor field.
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.params.cursor = Some(cursor.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, IdentityMatchListRequest> {
    type Output = httpclient::InMemoryResult<crate::model::IdentityMatchListResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/identity/match/list";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.count {
                r = r.json(serde_json::json!({ "count" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.cursor {
                r = r.json(serde_json::json!({ "cursor" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "end_time" : self.params.end_time }));
            r = r.json(serde_json::json!({ "start_time" : self.params.start_time }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List Link Identity Match attempts

Returns a chronological history of Link-originated Identity Match attempts for a client, ordered by creation time with the oldest attempt first.

This endpoint requires separate enablement in addition to access to Identity Match. To request endpoint access, contact your account manager or [submit a product access support ticket](https://dashboard.plaid.com/support/new/product-and-development/product-troubleshooting/request-product-access).

Results are retained for up to one year. Attempts marked as deleted are omitted.

See endpoint docs at <https://plaid.com/docs/api/products/identity/#identitymatchlist>.*/
    pub fn identity_match_list(
        &self,
        end_time: chrono::DateTime<chrono::Utc>,
        start_time: chrono::DateTime<chrono::Utc>,
    ) -> FluentRequest<'_, IdentityMatchListRequest> {
        FluentRequest {
            client: self,
            params: IdentityMatchListRequest {
                count: None,
                cursor: None,
                end_time,
                start_time,
            },
        }
    }
}
