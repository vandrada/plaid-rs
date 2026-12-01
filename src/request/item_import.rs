use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{ItemImportRequestOptions, Products, ItemImportRequestUserAuth};
/**You should use this struct via [`PlaidClient::item_import`].

On request success, this will return a [`ItemImportResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemImportRequest {
    pub institution_id: Option<String>,
    pub options: Option<ItemImportRequestOptions>,
    pub products: Option<Vec<Products>>,
    pub user_auth: ItemImportRequestUserAuth,
}
impl FluentRequest<'_, ItemImportRequest> {
    ///Set the value of the institution_id field.
    pub fn institution_id(mut self, institution_id: &str) -> Self {
        self.params.institution_id = Some(institution_id.to_owned());
        self
    }
    ///Set the value of the options field.
    pub fn options(mut self, options: ItemImportRequestOptions) -> Self {
        self.params.options = Some(options);
        self
    }
    ///Set the value of the products field.
    pub fn products(mut self, products: Vec<Products>) -> Self {
        self.params.products = Some(products);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ItemImportRequest> {
    type Output = httpclient::InMemoryResult<crate::model::ItemImportResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/item/import";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.institution_id {
                r = r.json(serde_json::json!({ "institution_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.products {
                r = r.json(serde_json::json!({ "products" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user_auth" : self.params.user_auth }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Import Item

`/item/import` creates an Item for one of your customers and returns an `access_token`, which the other Permissions Manager endpoints take in place of a customer identifier. You supply your own identifier for the customer as `user_auth.user_id`.

The endpoint is idempotent and the `access_token` it returns is long-lived: repeated calls for the same `user_auth.user_id` return the same token.

Upon creating an Item via `/item/import`, Plaid will automatically begin an extraction of that Item through the data provider API endpoints you have already integrated.*/
    pub fn item_import(
        &self,
        user_auth: ItemImportRequestUserAuth,
    ) -> FluentRequest<'_, ItemImportRequest> {
        FluentRequest {
            client: self,
            params: ItemImportRequest {
                institution_id: None,
                options: None,
                products: None,
                user_auth,
            },
        }
    }
}
