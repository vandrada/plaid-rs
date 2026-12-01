use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::NetworkStatusGetUser;
/**You should use this struct via [`PlaidClient::network_status_get`].

On request success, this will return a [`NetworkStatusGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStatusGetRequest {
    pub template_id: Option<String>,
    pub user: NetworkStatusGetUser,
}
impl FluentRequest<'_, NetworkStatusGetRequest> {
    ///Set the value of the template_id field.
    pub fn template_id(mut self, template_id: &str) -> Self {
        self.params.template_id = Some(template_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, NetworkStatusGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::NetworkStatusGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/network/status/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.template_id {
                r = r.json(serde_json::json!({ "template_id" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user" : self.params.user }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Check a user's Plaid Network status

The `/network/status/get` endpoint can be used to check whether Plaid has a matching profile for the user.
This is useful for determining if a user is eligible for a streamlined experience, such as Layer. To access this endpoint, contact your Plaid account manager.

Note: it is strongly recommended to check for Layer eligibility in the frontend. `/network/status/get` should only be used for checking Layer eligibility if a frontend check is not possible for your use case.
For instructions on performing a frontend eligibility check, see the [Layer documentation](https://plaid.com/docs/layer/#integration-overview).

See endpoint docs at <https://plaid.com/docs/api/network/#networkstatusget>.*/
    pub fn network_status_get(
        &self,
        user: NetworkStatusGetUser,
    ) -> FluentRequest<'_, NetworkStatusGetRequest> {
        FluentRequest {
            client: self,
            params: NetworkStatusGetRequest {
                template_id: None,
                user,
            },
        }
    }
}
