use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{CraReportDecisionStage, CraReportProduct};
/**You should use this struct via [`PlaidClient::cra_report_create`].

On request success, this will return a [`CraReportCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraReportCreateRequest {
    pub client_report_id: Option<String>,
    pub consumer_report_permissible_purpose: serde_json::Value,
    pub days_requested: Option<i64>,
    pub days_required: Option<i64>,
    pub decision_stage: CraReportDecisionStage,
    pub include_identity_match: Option<bool>,
    pub include_investments: Option<bool>,
    pub products: Vec<CraReportProduct>,
    pub scope: serde_json::Value,
    pub user_id: String,
    pub webhook: Option<String>,
}
pub struct CraReportCreateRequired<'a> {
    pub consumer_report_permissible_purpose: serde_json::Value,
    pub decision_stage: CraReportDecisionStage,
    pub products: Vec<CraReportProduct>,
    pub scope: serde_json::Value,
    pub user_id: &'a str,
}
impl FluentRequest<'_, CraReportCreateRequest> {
    ///Set the value of the client_report_id field.
    pub fn client_report_id(mut self, client_report_id: &str) -> Self {
        self.params.client_report_id = Some(client_report_id.to_owned());
        self
    }
    ///Set the value of the days_requested field.
    pub fn days_requested(mut self, days_requested: i64) -> Self {
        self.params.days_requested = Some(days_requested);
        self
    }
    ///Set the value of the days_required field.
    pub fn days_required(mut self, days_required: i64) -> Self {
        self.params.days_required = Some(days_required);
        self
    }
    ///Set the value of the include_identity_match field.
    pub fn include_identity_match(mut self, include_identity_match: bool) -> Self {
        self.params.include_identity_match = Some(include_identity_match);
        self
    }
    ///Set the value of the include_investments field.
    pub fn include_investments(mut self, include_investments: bool) -> Self {
        self.params.include_investments = Some(include_investments);
        self
    }
    ///Set the value of the webhook field.
    pub fn webhook(mut self, webhook: &str) -> Self {
        self.params.webhook = Some(webhook.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CraReportCreateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::CraReportCreateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/report/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.client_report_id {
                r = r.json(serde_json::json!({ "client_report_id" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "consumer_report_permissible_purpose" : self.params
                        .consumer_report_permissible_purpose }
                    ),
                );
            if let Some(ref unwrapped) = self.params.days_requested {
                r = r.json(serde_json::json!({ "days_requested" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.days_required {
                r = r.json(serde_json::json!({ "days_required" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!({ "decision_stage" : self.params.decision_stage }),
                );
            if let Some(ref unwrapped) = self.params.include_identity_match {
                r = r.json(serde_json::json!({ "include_identity_match" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.include_investments {
                r = r.json(serde_json::json!({ "include_investments" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "products" : self.params.products }));
            r = r.json(serde_json::json!({ "scope" : self.params.scope }));
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            if let Some(ref unwrapped) = self.params.webhook {
                r = r.json(serde_json::json!({ "webhook" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Generate an updated Consumer Report for your user

`/cra/report/create` generates a Consumer Report for a user. With `scope` set to `PLAID_NETWORK`, the report is generated from the Plaid Network view of the user's profile. With `CLIENT_USER`, the report is generated from only the Items the user linked to your client.

Each requested product is generated asynchronously. Use the returned `report_id` to retrieve the report once its products are ready.

See endpoint docs at <https://plaid.com/docs/api/products/check/#crareportcreate>.*/
    pub fn cra_report_create(
        &self,
        args: CraReportCreateRequired,
    ) -> FluentRequest<'_, CraReportCreateRequest> {
        FluentRequest {
            client: self,
            params: CraReportCreateRequest {
                client_report_id: None,
                consumer_report_permissible_purpose: args
                    .consumer_report_permissible_purpose,
                days_requested: None,
                days_required: None,
                decision_stage: args.decision_stage,
                include_identity_match: None,
                include_investments: None,
                products: args.products,
                scope: args.scope,
                user_id: args.user_id.to_owned(),
                webhook: None,
            },
        }
    }
}
