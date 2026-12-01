use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::ProductsTerminateReasonCode;
/**You should use this struct via [`PlaidClient::item_products_terminate`].

On request success, this will return a [`ItemProductsTerminateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemProductsTerminateRequest {
    pub access_token: String,
    pub reason_code: ProductsTerminateReasonCode,
    pub reason_note: Option<String>,
}
impl FluentRequest<'_, ItemProductsTerminateRequest> {
    ///Set the value of the reason_note field.
    pub fn reason_note(mut self, reason_note: &str) -> Self {
        self.params.reason_note = Some(reason_note.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ItemProductsTerminateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ItemProductsTerminateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/item/products/terminate";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = r.json(serde_json::json!({ "reason_code" : self.params.reason_code }));
            if let Some(ref unwrapped) = self.params.reason_note {
                r = r.json(serde_json::json!({ "reason_note" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Terminate products for an Item

The `/item/products/terminate` endpoint allows you to terminate an Item. Once terminated, the `access_token` associated with the Item is no longer valid, billing for the Item's products is ended, and relevant webhooks are fired.

`/item/products/terminate` is the recommended way to offboard users or disconnect accounts linked via Plaid.

See endpoint docs at <https://plaid.com/docs/api/items/#itemproductsterminate>.*/
    pub fn item_products_terminate(
        &self,
        access_token: &str,
        reason_code: ProductsTerminateReasonCode,
    ) -> FluentRequest<'_, ItemProductsTerminateRequest> {
        FluentRequest {
            client: self,
            params: ItemProductsTerminateRequest {
                access_token: access_token.to_owned(),
                reason_code,
                reason_note: None,
            },
        }
    }
}
