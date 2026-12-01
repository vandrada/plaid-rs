use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    ConsumerReportPermissiblePurpose, CraCreditProfileInquiryType,
    CraCreditProfileReportType, CraCreditProfileReportVersion,
};
/**You should use this struct via [`PlaidClient::cra_credit_profile_report_get`].

On request success, this will return a [`CraCreditProfileReportGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraCreditProfileReportGetRequest {
    pub client_report_id: String,
    pub consumer_report_permissible_purpose: ConsumerReportPermissiblePurpose,
    pub inquiry_type: CraCreditProfileInquiryType,
    pub report_type: CraCreditProfileReportType,
    pub user_id: String,
    pub version: CraCreditProfileReportVersion,
}
pub struct CraCreditProfileReportGetRequired<'a> {
    pub client_report_id: &'a str,
    pub consumer_report_permissible_purpose: ConsumerReportPermissiblePurpose,
    pub inquiry_type: CraCreditProfileInquiryType,
    pub report_type: CraCreditProfileReportType,
    pub user_id: &'a str,
    pub version: CraCreditProfileReportVersion,
}
impl FluentRequest<'_, CraCreditProfileReportGetRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, CraCreditProfileReportGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraCreditProfileReportGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/credit_profile/report/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "client_report_id" : self.params.client_report_id }
                    ),
                );
            r = r
                .json(
                    serde_json::json!(
                        { "consumer_report_permissible_purpose" : self.params
                        .consumer_report_permissible_purpose }
                    ),
                );
            r = r.json(serde_json::json!({ "inquiry_type" : self.params.inquiry_type }));
            r = r.json(serde_json::json!({ "report_type" : self.params.report_type }));
            r = r.json(serde_json::json!({ "user_id" : self.params.user_id }));
            r = r.json(serde_json::json!({ "version" : self.params.version }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve the credit profile report for a user

`/cra/credit_profile/report/get` retrieves a credit profile report for a user.

See endpoint docs at <https://plaid.com/docs/none/>.*/
    pub fn cra_credit_profile_report_get(
        &self,
        args: CraCreditProfileReportGetRequired,
    ) -> FluentRequest<'_, CraCreditProfileReportGetRequest> {
        FluentRequest {
            client: self,
            params: CraCreditProfileReportGetRequest {
                client_report_id: args.client_report_id.to_owned(),
                consumer_report_permissible_purpose: args
                    .consumer_report_permissible_purpose,
                inquiry_type: args.inquiry_type,
                report_type: args.report_type,
                user_id: args.user_id.to_owned(),
                version: args.version,
            },
        }
    }
}
