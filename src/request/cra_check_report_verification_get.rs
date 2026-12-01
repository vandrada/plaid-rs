use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    CraCheckReportVerificationGetEmploymentRefreshOptions,
    CraCheckReportVerificationGetReportType,
};
/**You should use this struct via [`PlaidClient::cra_check_report_verification_get`].

On request success, this will return a [`CraCheckReportVerificationGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportVerificationGetRequest {
    pub employment_refresh_options: Option<
        CraCheckReportVerificationGetEmploymentRefreshOptions,
    >,
    pub reports_requested: Vec<CraCheckReportVerificationGetReportType>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraCheckReportVerificationGetRequest> {
    ///Set the value of the employment_refresh_options field.
    pub fn employment_refresh_options(
        mut self,
        employment_refresh_options: CraCheckReportVerificationGetEmploymentRefreshOptions,
    ) -> Self {
        self.params.employment_refresh_options = Some(employment_refresh_options);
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
for FluentRequest<'a, CraCheckReportVerificationGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraCheckReportVerificationGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/verification/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.employment_refresh_options {
                r = r
                    .json(
                        serde_json::json!({ "employment_refresh_options" : unwrapped }),
                    );
            }
            r = r
                .json(
                    serde_json::json!(
                        { "reports_requested" : self.params.reports_requested }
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
    /**Retrieve various home lending reports for a user

This endpoint allows you to retrieve home lending reports for a user. To obtain a VoA or Employment Refresh report, you need to make sure that `cra_base_report` is included in the `products` parameter when calling `/link/token/create` or `/cra/check_report/create`.

You should call this endpoint after you've received a `CHECK_REPORT_READY` or a `USER_CHECK_REPORT_READY` webhook, either after the Link session for the user or after calling `/cra/check_report/create`.

If the most recent consumer report for the user doesn't have sufficient data to generate the report, or the consumer report has expired, you will receive an error indicating that you should create a new consumer report by calling `/cra/check_report/create`.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportverificationget>.*/
    pub fn cra_check_report_verification_get(
        &self,
        reports_requested: Vec<CraCheckReportVerificationGetReportType>,
    ) -> FluentRequest<'_, CraCheckReportVerificationGetRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportVerificationGetRequest {
                employment_refresh_options: None,
                reports_requested,
                user_id: None,
                user_token: None,
            },
        }
    }
}
