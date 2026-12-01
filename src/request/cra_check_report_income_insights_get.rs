use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    CraCheckReportPermissiblePurpose, CraCheckReportIncomeInsightsGetOptions,
};
/**You should use this struct via [`PlaidClient::cra_check_report_income_insights_get`].

On request success, this will return a [`CraCheckReportIncomeInsightsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportIncomeInsightsGetRequest {
    pub consumer_report_permissible_purpose: Option<CraCheckReportPermissiblePurpose>,
    pub options: Option<CraCheckReportIncomeInsightsGetOptions>,
    pub report_id: Option<String>,
    pub third_party_user_token: Option<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraCheckReportIncomeInsightsGetRequest> {
    ///Set the value of the consumer_report_permissible_purpose field.
    pub fn consumer_report_permissible_purpose(
        mut self,
        consumer_report_permissible_purpose: CraCheckReportPermissiblePurpose,
    ) -> Self {
        self.params.consumer_report_permissible_purpose = Some(
            consumer_report_permissible_purpose,
        );
        self
    }
    ///Set the value of the options field.
    pub fn options(mut self, options: CraCheckReportIncomeInsightsGetOptions) -> Self {
        self.params.options = Some(options);
        self
    }
    ///Set the value of the report_id field.
    pub fn report_id(mut self, report_id: &str) -> Self {
        self.params.report_id = Some(report_id.to_owned());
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
for FluentRequest<'a, CraCheckReportIncomeInsightsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraCheckReportIncomeInsightsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/income_insights/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.consumer_report_permissible_purpose
            {
                r = r
                    .json(
                        serde_json::json!(
                            { "consumer_report_permissible_purpose" : unwrapped }
                        ),
                    );
            }
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.report_id {
                r = r.json(serde_json::json!({ "report_id" : unwrapped }));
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
    /**Retrieve income insights from your user's banks

This endpoint allows you to retrieve the Income Insights report for your user. You should call this endpoint after you've received a `CHECK_REPORT_READY` or a `USER_CHECK_REPORT_READY` webhook, either after the Link session for the user or after calling `/cra/check_report/create`. If the most recent consumer report for the user doesn't have sufficient data to generate the report, or the consumer report has expired, you will receive an error indicating that you should create a new consumer report by calling `/cra/check_report/create`.

NOTE: The following schema was updated in April 2026 to reflect the response when the provided version is "II2". Please see [this document](https://docs.google.com/document/d/1kQkQ7FOgFaC4n-sUGUk74hoXZNY_L_nJeCuMe7Keip4/edit?tab=t.0#heading=h.rudamzinus2i) for guidance on migrating to II2 if you are currently using the II1 version, and [this section](https://docs.google.com/document/d/1kQkQ7FOgFaC4n-sUGUk74hoXZNY_L_nJeCuMe7Keip4/edit?tab=t.0#bookmark=id.tdcc2wpk0h60) for an example II1 response along with its [documentation](https://docs.google.com/document/d/1kQkQ7FOgFaC4n-sUGUk74hoXZNY_L_nJeCuMe7Keip4/edit?tab=t.36c85n2ircqk#heading=h.79dwr5c1iszl).

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportincome_insightsget>.*/
    pub fn cra_check_report_income_insights_get(
        &self,
    ) -> FluentRequest<'_, CraCheckReportIncomeInsightsGetRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportIncomeInsightsGetRequest {
                consumer_report_permissible_purpose: None,
                options: None,
                report_id: None,
                third_party_user_token: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
