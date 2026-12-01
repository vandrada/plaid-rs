use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CraPdfAddOns;
/**You should use this struct via [`PlaidClient::cra_check_report_pdf_get`].

On request success, this will return a [`()`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCheckReportPdfGetRequest {
    pub add_ons: Option<Vec<CraPdfAddOns>>,
    pub third_party_user_token: Option<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CraCheckReportPdfGetRequest> {
    ///Set the value of the add_ons field.
    pub fn add_ons(mut self, add_ons: Vec<CraPdfAddOns>) -> Self {
        self.params.add_ons = Some(add_ons);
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
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, CraCheckReportPdfGetRequest> {
    type Output = httpclient::InMemoryResult<()>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/check_report/pdf/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.add_ons {
                r = r.json(serde_json::json!({ "add_ons" : unwrapped }));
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
    /**Retrieve a Consumer Report as a PDF

`/cra/check_report/pdf/get` retrieves the most recent Consumer Report in PDF format. The most recent Base Report for the user is always included. Use the `add_ons` field to also include the most recent Income Insights, Partner Insights or LendScore report in the PDF.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cracheck_reportpdfget>.*/
    pub fn cra_check_report_pdf_get(
        &self,
    ) -> FluentRequest<'_, CraCheckReportPdfGetRequest> {
        FluentRequest {
            client: self,
            params: CraCheckReportPdfGetRequest {
                add_ons: None,
                third_party_user_token: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
