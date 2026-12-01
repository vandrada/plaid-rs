use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::transactions_rules_remove`].

On request success, this will return a [`TransactionsRulesRemoveResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionsRulesRemoveRequest {
    pub client_user_id: String,
    pub rule_id: String,
}
impl FluentRequest<'_, TransactionsRulesRemoveRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, TransactionsRulesRemoveRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransactionsRulesRemoveResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/transactions/rules/v1/remove";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "client_user_id" : self.params.client_user_id }),
                );
            r = r.json(serde_json::json!({ "rule_id" : self.params.rule_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Remove transaction rule

The `/beta/transactions/rules/v1/remove` endpoint is used to remove a transaction rule.*/
    pub fn transactions_rules_remove(
        &self,
        client_user_id: &str,
        rule_id: &str,
    ) -> FluentRequest<'_, TransactionsRulesRemoveRequest> {
        FluentRequest {
            client: self,
            params: TransactionsRulesRemoveRequest {
                client_user_id: client_user_id.to_owned(),
                rule_id: rule_id.to_owned(),
            },
        }
    }
}
