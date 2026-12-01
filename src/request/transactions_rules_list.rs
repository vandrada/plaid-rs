use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::transactions_rules_list`].

On request success, this will return a [`TransactionsRulesListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionsRulesListRequest {
    pub client_user_id: String,
}
impl FluentRequest<'_, TransactionsRulesListRequest> {}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, TransactionsRulesListRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransactionsRulesListResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/transactions/rules/v1/list";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "client_user_id" : self.params.client_user_id }),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Return a list of rules created for the end user.

The `/beta/transactions/rules/v1/list` returns a list of transaction rules created for the end user specified by `client_user_id`.*/
    pub fn transactions_rules_list(
        &self,
        client_user_id: &str,
    ) -> FluentRequest<'_, TransactionsRulesListRequest> {
        FluentRequest {
            client: self,
            params: TransactionsRulesListRequest {
                client_user_id: client_user_id.to_owned(),
            },
        }
    }
}
