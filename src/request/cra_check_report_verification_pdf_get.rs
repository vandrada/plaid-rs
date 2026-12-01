use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CraCheckReportVerificationPdfReportType;
/**You should use this struct via [`PlaidClient::cra_check_report_verification_pdf_get`].

On request success, this will return a [`()`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportVerificationPdfGetRequest {
    pub hide_gse_details: Option<bool>,
    pub report_requested: Option<serde_json::Value>,
    pub reports_requested: Option<Vec<CraCheckReportVerificationPdfReportType>>,
    pub third_party_user_token: Option<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraCheckReportVerificationPdfGetRequest> {
    ///Set the value of the hide_gse_details field.
    pub fn hide_gse_details(mut self, hide_gse_details: bool) -> Self {
        self.params.hide_gse_details = Some(hide_gse_details);
        self
    }
    ///Set the value of the report_requested field.
    pub fn report_requested(mut self, report_requested: serde_json::Value) -> Self {
        self.params.report_requested = Some(report_requested);
        self
    }
    ///Set the value of the reports_requested field.
    pub fn reports_requested(
        mut self,
        reports_requested: Vec<CraCheckReportVerificationPdfReportType>,
    ) -> Self {
        self.params.reports_requested = Some(reports_requested);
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
for FluentRequest<'a, CraCheckReportVerificationPdfGetRequest> {
    type Output = httpclient::InMemoryResult<()>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/verification/pdf/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.hide_gse_details {
                r = r.json(serde_json::json!({ "hide_gse_details" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.report_requested {
                r = r.json(serde_json::json!({ "report_requested" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.reports_requested {
                r = r.json(serde_json::json!({ "reports_requested" : unwrapped }));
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
    /**Retrieve a Consumer Report as a Verification PDF

The `/cra/check_report/verification/pdf/get` endpoint retrieves the most recent Consumer Report in PDF format, specifically formatted for Home Lending verification use cases. Before calling this endpoint, ensure that you've created a VOA report through Link or the `/cra/check_report/create` endpoint, and have received a `CHECK_REPORT_READY` or a `USER_CHECK_REPORT_READY` webhook.

The response to `/cra/check_report/verification/pdf/get` is the PDF binary data. The `request_id`  is returned in the `Plaid-Request-ID` header.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportverificationpdfget>.*/
    pub fn cra_check_report_verification_pdf_get(
        &self,
    ) -> FluentRequest<'_, CraCheckReportVerificationPdfGetRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportVerificationPdfGetRequest {
                hide_gse_details: None,
                report_requested: None,
                reports_requested: None,
                third_party_user_token: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
