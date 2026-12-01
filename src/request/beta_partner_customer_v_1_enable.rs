use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::Products;
/**You should use this struct via [`PlaidClient::beta_partner_customer_v1_enable`].

On request success, this will return a [`BetaPartnerCustomerV1EnableResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaPartnerCustomerV1EnableRequest {
    pub end_customer_client_id: String,
    pub products: Option<Vec<Products>>,
}
impl FluentRequest<'_, BetaPartnerCustomerV1EnableRequest> {
    ///Set the value of the products field.
    pub fn products(mut self, products: Vec<Products>) -> Self {
        self.params.products = Some(products);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaPartnerCustomerV1EnableRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaPartnerCustomerV1EnableResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/partner/customer/v1/enable";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "end_customer_client_id" : self.params.end_customer_client_id }
                    ),
                );
            if let Some(ref unwrapped) = self.params.products {
                r = r.json(serde_json::json!({ "products" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Enables a Plaid reseller's end customer in the Production environment.

The `/beta/partner/customer/v1/enable` endpoint is used by reseller partners to enable an end customer in the full Production environment.

See endpoint docs at <https://plaid.com/docs/api/partner/#partnercustomerenable>.*/
    pub fn beta_partner_customer_v1_enable(
        &self,
        end_customer_client_id: &str,
    ) -> FluentRequest<'_, BetaPartnerCustomerV1EnableRequest> {
        FluentRequest {
            client: self,
            params: BetaPartnerCustomerV1EnableRequest {
                end_customer_client_id: end_customer_client_id.to_owned(),
                products: None,
            },
        }
    }
}
