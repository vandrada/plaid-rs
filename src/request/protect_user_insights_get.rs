use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::protect_user_insights_get`].

On request success, this will return a [`ProtectUserInsightsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectUserInsightsGetRequest {
    pub client_user_id: Option<String>,
    pub user_id: Option<String>,
}
impl FluentRequest<'_, ProtectUserInsightsGetRequest> {
    ///Set the value of the client_user_id field.
    pub fn client_user_id(mut self, client_user_id: &str) -> Self {
        self.params.client_user_id = Some(client_user_id.to_owned());
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ProtectUserInsightsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProtectUserInsightsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/user/insights/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.client_user_id {
                r = r.json(serde_json::json!({ "client_user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get Protect user insights

Use this endpoint to get basic information about a user as it relates to their fraud profile with Protect.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectuserinsightsget>.*/
    pub fn protect_user_insights_get(
        &self,
    ) -> FluentRequest<'_, ProtectUserInsightsGetRequest> {
        FluentRequest {
            client: self,
            params: ProtectUserInsightsGetRequest {
                client_user_id: None,
                user_id: None,
            },
        }
    }
}
