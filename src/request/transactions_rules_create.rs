use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::TransactionsRuleDetails;
/**You should use this struct via [`PlaidClient::transactions_rules_create`].

On request success, this will return a [`TransactionsRulesCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionsRulesCreateRequest {
    pub client_user_id: String,
    pub pfc_detailed_category: String,
    pub pfc_primary_category: String,
    pub rule_details: TransactionsRuleDetails,
}
pub struct TransactionsRulesCreateRequired<'a> {
    pub client_user_id: &'a str,
    pub pfc_detailed_category: &'a str,
    pub pfc_primary_category: &'a str,
    pub rule_details: TransactionsRuleDetails,
}
impl FluentRequest<'_, TransactionsRulesCreateRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, TransactionsRulesCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransactionsRulesCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/transactions/rules/v1/create";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "client_user_id" : self.params.client_user_id }),
                );
            r = r
                .json(
                    serde_json::json!(
                        { "pfc_detailed_category" : self.params.pfc_detailed_category }
                    ),
                );
            r = r
                .json(
                    serde_json::json!(
                        { "pfc_primary_category" : self.params.pfc_primary_category }
                    ),
                );
            r = r.json(serde_json::json!({ "rule_details" : self.params.rule_details }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create transaction category rule

The `/beta/transactions/rules/v1/create` endpoint creates transaction categorization rules.

Rules will be applied on the Item's transactions returned in `/transactions/get` response.

The product is currently in beta. To request access, contact transactions-feedback@plaid.com.*/
    pub fn transactions_rules_create(
        &self,
        args: TransactionsRulesCreateRequired,
    ) -> FluentRequest<'_, TransactionsRulesCreateRequest> {
        FluentRequest {
            client: self,
            params: TransactionsRulesCreateRequest {
                client_user_id: args.client_user_id.to_owned(),
                pfc_detailed_category: args.pfc_detailed_category.to_owned(),
                pfc_primary_category: args.pfc_primary_category.to_owned(),
                rule_details: args.rule_details,
            },
        }
    }
}
