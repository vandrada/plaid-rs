use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::ProductsTerminateReasonCode;
/**You should use this struct via [`PlaidClient::user_products_terminate`].

On request success, this will return a [`UserProductsTerminateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProductsTerminateRequest {
    pub reason_code: ProductsTerminateReasonCode,
    pub reason_note: Option<String>,
    pub user_id: String,
}
impl FluentRequest<'_, UserProductsTerminateRequest> {
    ///Set the value of the reason_note field.
    pub fn reason_note(mut self, reason_note: &str) -> Self {
        self.params.reason_note = Some(reason_note.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserProductsTerminateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::UserProductsTerminateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/products/terminate";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "reason_code" : self.params.reason_code }));
            if let Some(ref unwrapped) = self.params.reason_note {
                r = r.json(serde_json::json!({ "reason_note" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Terminate products for a user

Terminates Financial Management, Plaid Protect, and Servicing products associated with a `user_id`. Use this endpoint when offboarding a user or ending their subscriptions. Item access tokens are not required.

For Financial Management products, including Transactions, Liabilities, and Investments, this endpoint removes each associated Item that contains one of these products. Removal makes the Item inaccessible, initiates deletion of its product data, and terminates its per-Item subscription billing. The entire Item is removed, including access to any other products on that Item. To connect the accounts again, the user must complete Link to create a new Item.

If the user has at least one associated Item and every associated Item contains a Financial Management product, this endpoint also removes the associated Plaid user. The removed `user_id` can no longer be used to access the user.

For Plaid Protect, this endpoint terminates Protect products. For Servicing, it cancels the subscription and preserves CRA Items and historical data for future report requests.

To learn how terminating products affects billing, see [Billing](https://plaid.com/docs/account/billing/#subscription-fee).

See endpoint docs at <https://plaid.com/docs/api/users/#userproductsterminate>.*/
    pub fn user_products_terminate(
        &self,
        reason_code: ProductsTerminateReasonCode,
        user_id: &str,
    ) -> FluentRequest<'_, UserProductsTerminateRequest> {
        FluentRequest {
            client: self,
            params: UserProductsTerminateRequest {
                reason_code,
                reason_note: None,
                user_id: user_id.to_owned(),
            },
        }
    }
}
