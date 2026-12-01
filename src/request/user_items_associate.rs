use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::user_items_associate`].

On request success, this will return a [`UserItemsAssociateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserItemsAssociateRequest {
    pub item_ids: Vec<String>,
    pub user_id: String,
}
impl FluentRequest<'_, UserItemsAssociateRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserItemsAssociateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserItemsAssociateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/items/associate";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "item_ids" : self.params.item_ids }));
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Associate Items to a User

Associates Items with a `user_id`. If an Item is already associated with a different `user_id`, calling this endpoint will disassociate it from that User and reassociate it with the target User instead. A single request can associate up to 100 Items.

See endpoint docs at <https://plaid.com/docs/api/users/#useritemsassociate>.*/
    pub fn user_items_associate(
        &self,
        item_ids: &[&str],
        user_id: &str,
    ) -> FluentRequest<'_, UserItemsAssociateRequest> {
        FluentRequest {
            client: self,
            params: UserItemsAssociateRequest {
                item_ids: item_ids.iter().map(|&x| x.to_owned()).collect(),
                user_id: user_id.to_owned(),
            },
        }
    }
}
