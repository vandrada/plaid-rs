use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_partner_customer_v1_get`].

On request success, this will return a [`BetaPartnerCustomerV1GetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaPartnerCustomerV1GetRequest {
    pub client_id: Option<String>,
    pub end_customer_client_id: String,
    pub secret: Option<String>,
}
impl FluentRequest<'_, BetaPartnerCustomerV1GetRequest> {
    ///Set the value of the client_id field.
    pub fn client_id(mut self, client_id: &str) -> Self {
        self.params.client_id = Some(client_id.to_owned());
        self
    }
    ///Set the value of the secret field.
    pub fn secret(mut self, secret: &str) -> Self {
        self.params.secret = Some(secret.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaPartnerCustomerV1GetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaPartnerCustomerV1GetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/partner/customer/v1/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.client_id {
                r = r.json(serde_json::json!({ "client_id" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "end_customer_client_id" : self.params.end_customer_client_id }
                    ),
                );
            if let Some(ref unwrapped) = self.params.secret {
                r = r.json(serde_json::json!({ "secret" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieves the details of a Plaid reseller's end customer.

The `/beta/partner/customer/v1/get` endpoint is used by reseller partners to retrieve data about a single end customer.

See endpoint docs at <https://plaid.com/docs/api/partner/#partnercustomerget>.*/
    pub fn beta_partner_customer_v1_get(
        &self,
        end_customer_client_id: &str,
    ) -> FluentRequest<'_, BetaPartnerCustomerV1GetRequest> {
        FluentRequest {
            client: self,
            params: BetaPartnerCustomerV1GetRequest {
                client_id: None,
                end_customer_client_id: end_customer_client_id.to_owned(),
                secret: None,
            },
        }
    }
}
