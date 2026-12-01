use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::MonitoringConsumerReportPermissiblePurpose;
/**You should use this struct via [`PlaidClient::cra_monitoring_insights_get`].

On request success, this will return a [`CraMonitoringInsightsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraMonitoringInsightsGetRequest {
    pub consumer_report_permissible_purpose: MonitoringConsumerReportPermissiblePurpose,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraMonitoringInsightsGetRequest> {
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
    ///Set the value of the user_token field.
    pub fn user_token(mut self, user_token: &str) -> Self {
        self.params.user_token = Some(user_token.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraMonitoringInsightsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraMonitoringInsightsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/monitoring_insights/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "consumer_report_permissible_purpose" : self.params
                        .consumer_report_permissible_purpose }
                    ),
                );
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**(Legacy) Retrieve a Cash Flow Updates report

This endpoint allows you to retrieve a Cash Flow Updates report by passing in the `user_id` referred to in the webhook you received. This endpoint is part of the legacy Cash Flow Updates product and is available only to integrations already using it. CRA Servicing has no direct equivalent; other integrations should handle the `CRA_REPORT_UPDATED` webhook and pass its `report_id` to the relevant product `/get` endpoint, such as `/cra/check_report/base_report/get`.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cramonitoring_insightsget>.*/
    pub fn cra_monitoring_insights_get(
        &self,
        consumer_report_permissible_purpose: MonitoringConsumerReportPermissiblePurpose,
    ) -> FluentRequest<'_, CraMonitoringInsightsGetRequest> {
        FluentRequest {
            client: self,
            params: CraMonitoringInsightsGetRequest {
                consumer_report_permissible_purpose,
                user_id: None,
                user_token: None,
            },
        }
    }
}
