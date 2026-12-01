use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CraCheckReportNetworkInsightsGetOptions;
/**You should use this struct via [`PlaidClient::cra_check_report_network_insights_get`].

On request success, this will return a [`CraCheckReportNetworkInsightsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportNetworkInsightsGetRequest {
    pub options: Option<CraCheckReportNetworkInsightsGetOptions>,
    pub third_party_user_token: Option<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraCheckReportNetworkInsightsGetRequest> {
    ///Set the value of the options field.
    pub fn options(mut self, options: CraCheckReportNetworkInsightsGetOptions) -> Self {
        self.params.options = Some(options);
        self
    }
    ///Set the value of the third_party_user_token field.
    pub fn third_party_user_token(mut self, third_party_user_token: &str) -> Self {
        self.params.third_party_user_token = Some(third_party_user_token.to_owned());
        self
    }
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
for FluentRequest<'a, CraCheckReportNetworkInsightsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraCheckReportNetworkInsightsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/network_insights/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.third_party_user_token {
                r = r.json(serde_json::json!({ "third_party_user_token" : unwrapped }));
            }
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
    /**Retrieve network attributes for the user

This endpoint allows you to retrieve the Network Insights report for your user. You should call this endpoint after you've received a `CHECK_REPORT_READY` or a `USER_CHECK_REPORT_READY` webhook, either after the Link session for the user or after calling `/cra/check_report/create`. If the most recent consumer report for the user doesn't have sufficient data to generate the report, or the consumer report has expired, you will receive an error indicating that you should create a new consumer report by calling `/cra/check_report/create`.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportnetwork_insightsget>.*/
    pub fn cra_check_report_network_insights_get(
        &self,
    ) -> FluentRequest<'_, CraCheckReportNetworkInsightsGetRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportNetworkInsightsGetRequest {
                options: None,
                third_party_user_token: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
