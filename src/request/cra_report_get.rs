use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{CraReportDecisionStage, CraReportGetRequestProduct, CraReportScope};
/**You should use this struct via [`PlaidClient::cra_report_get`].

On request success, this will return a [`CraReportGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportGetRequest {
    pub consumer_report_permissible_purpose: serde_json::Value,
    pub decision_stage: CraReportDecisionStage,
    pub products: Vec<CraReportGetRequestProduct>,
    pub report_id: Option<serde_json::Value>,
    pub scope: Option<CraReportScope>,
    pub user_id: String,
}
pub struct CraReportGetRequired<'a> {
    pub consumer_report_permissible_purpose: serde_json::Value,
    pub decision_stage: CraReportDecisionStage,
    pub products: Vec<CraReportGetRequestProduct>,
    pub user_id: &'a str,
}
impl FluentRequest<'_, CraReportGetRequest> {
    ///Set the value of the report_id field.
    pub fn report_id(mut self, report_id: serde_json::Value) -> Self {
        self.params.report_id = Some(report_id);
        self
    }
    ///Set the value of the scope field.
    pub fn scope(mut self, scope: CraReportScope) -> Self {
        self.params.scope = Some(scope);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CraReportGetRequest> {
    type Output = httpclient::InMemoryResult<crate::model::CraReportGetResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/report/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "consumer_report_permissible_purpose" : self.params
                        .consumer_report_permissible_purpose }
                    ),
                );
            r = r
                .json(
                    serde_json::json!({ "decision_stage" : self.params.decision_stage }),
                );
            r = r.json(serde_json::json!({ "products" : self.params.products }));
            if let Some(ref unwrapped) = self.params.report_id {
                r = r.json(serde_json::json!({ "report_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.scope {
                r = r.json(serde_json::json!({ "scope" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve a Consumer Report for your user

`/cra/report/get` retrieves a Consumer Report for a user.

See endpoint docs at <https://plaid.com/docs/api/products/check/#crareportget>.*/
    pub fn cra_report_get(
        &self,
        args: CraReportGetRequired,
    ) -> FluentRequest<'_, CraReportGetRequest> {
        FluentRequest {
            client: self,
            params: CraReportGetRequest {
                consumer_report_permissible_purpose: args
                    .consumer_report_permissible_purpose,
                decision_stage: args.decision_stage,
                products: args.products,
                report_id: None,
                scope: None,
                user_id: args.user_id.to_owned(),
            },
        }
    }
}
