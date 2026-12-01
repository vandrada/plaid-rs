use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::beta_cash_advance_income_insights_v1_get`].

On request success, this will return a [`BetaCashAdvanceIncomeInsightsV1GetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaCashAdvanceIncomeInsightsV1GetRequest {
    pub user_id: String,
}
impl FluentRequest<'_, BetaCashAdvanceIncomeInsightsV1GetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaCashAdvanceIncomeInsightsV1GetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaCashAdvanceIncomeInsightsV1GetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/cash_advance/income_insights/v1/get";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Get Cash Advance income insights

The `/beta/cash_advance/income_insights/v1/get` endpoint returns a user's top income streams across all of the user's active Items, ranked by historical net monthly income and capped at three, along with the next payment date and amount of the highest-ranked stream.

Only USD income streams are returned. If some, but not all, of the user's Items could not be evaluated, the response is based on the remaining Items.

See endpoint docs at <https://plaid.com/docs/api/products/beta/#betacashadvanceincomeinsightsv1get>.*/
    pub fn beta_cash_advance_income_insights_v1_get(
        &self,
        user_id: &str,
    ) -> FluentRequest<'_, BetaCashAdvanceIncomeInsightsV1GetRequest> {
        FluentRequest {
            client: self,
            params: BetaCashAdvanceIncomeInsightsV1GetRequest {
                user_id: user_id.to_owned(),
            },
        }
    }
}
