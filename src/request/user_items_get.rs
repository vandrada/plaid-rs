use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_items_get`].

On request success, this will return a [`UserItemsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserItemsGetRequest {
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, UserItemsGetRequest> {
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
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserItemsGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserItemsGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/items/get";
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
    /**Get Items associated with a User

Returns Items associated with a `user_id`, along with their corresponding statuses. Plaid associates an Item with a User when it has been successfully connected within a Link session initialized with that `user_id`.

See endpoint docs at <https://plaid.com/docs/api/users/#useritemsget>.*/
    pub fn user_items_get(&self) -> FluentRequest<'_, UserItemsGetRequest> {
        FluentRequest {
            client: self,
            params: UserItemsGetRequest {
                user_id: None,
                user_token: None,
            },
        }
    }
}
