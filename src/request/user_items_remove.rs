use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_items_remove`].

On request success, this will return a [`UserItemsRemoveResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserItemsRemoveRequest {
    pub item_ids: Vec<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, UserItemsRemoveRequest> {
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
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserItemsRemoveRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserItemsRemoveResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/items/remove";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "item_ids" : self.params.item_ids }));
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
    /**Remove Items from a User

Removes specific Items associated with a user. It is equivalent to calling `/item/remove` on each Item individually, but supports use cases (such as Plaid Check) where access tokens are not available. All specified Items must belong to the user or the entire operation fails. Similar to `/item/remove`, this deletes Item product data and terminates billing on the Item's products. Once removed, Items cannot be reconnected without going through Link again.
This endpoint is not intended to remove all data for a user, as it will only remove Items and no other data for the user. If the user has any user-based recurring subscription products (Financial Management, Plaid Protect, or CRA Servicing) and is deleting their account with your product, also call `/user/products/terminate` to end those subscriptions; per-Item billing is already terminated by this endpoint. For a user initiated data deletion request, see the [Consumer Service Center](https://plaid.com/check/consumer-service-center/) to revoke access to data.

See endpoint docs at <https://plaid.com/docs/api/users/#useritemsremove>.*/
    pub fn user_items_remove(
        &self,
        item_ids: &[&str],
    ) -> FluentRequest<'_, UserItemsRemoveRequest> {
        FluentRequest {
            client: self,
            params: UserItemsRemoveRequest {
                item_ids: item_ids.iter().map(|&x| x.to_owned()).collect(),
                user_id: None,
                user_token: None,
            },
        }
    }
}
