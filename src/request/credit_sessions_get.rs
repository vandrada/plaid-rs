use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::credit_sessions_get`].

On request success, this will return a [`CreditSessionsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditSessionsGetRequest {
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CreditSessionsGetRequest> {
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the user_token field.
    pub fn user_token(mut self, user_token: &str) -> Self {
        self.params.user_token = Some(user_token.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CreditSessionsGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::CreditSessionsGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/credit/sessions/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve Link sessions for your user

This endpoint can be used for your end users after they complete the Link flow. This endpoint returns a list of Link sessions that your user completed, where each session includes the results from the Link flow.

These results include details about the Item that was created and some product related metadata (showing, for example, whether the user finished the bank income verification step).

See endpoint docs at <https://plaid.com/docs/api/products/income/#creditsessionsget>.*/
    pub fn credit_sessions_get(&self) -> FluentRequest<'_, CreditSessionsGetRequest> {
        FluentRequest {
            client: self,
            params: CreditSessionsGetRequest {
                user_id: None,
                user_token: None,
            },
        }
    }
}
