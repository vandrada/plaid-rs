use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::AssetReportPdfGetRequestOptions;
/**You should use this struct via [`PlaidClient::asset_report_audit_copy_pdf_get`].

On request success, this will return a [`()`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetReportAuditCopyPdfGetRequest {
    pub audit_copy_token: String,
    pub options: Option<AssetReportPdfGetRequestOptions>,
}
impl FluentRequest<'_, AssetReportAuditCopyPdfGetRequest> {
    ///Set the value of the options field.
    pub fn options(mut self, options: AssetReportPdfGetRequestOptions) -> Self {
        self.params.options = Some(options);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, AssetReportAuditCopyPdfGetRequest> {
    type Output = httpclient::InMemoryResult<()>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/asset_report/audit_copy/pdf/get";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "audit_copy_token" : self.params.audit_copy_token }
                    ),
                );
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Retrieve a PDF Asset Report Audit Copy

The `/asset_report/audit_copy/pdf/get` endpoint retrieves an Asset Report Audit Copy in PDF format. The caller must provide the `audit_copy_token` that was shared via the `/asset_report/audit_copy/create` endpoint.

The response to `/asset_report/audit_copy/pdf/get` is the PDF binary data. The `request_id` is returned in the `Plaid-Request-ID` header.

[View a sample PDF Asset Report](https://plaid.com/documents/sample-asset-report.pdf).

See endpoint docs at <https://plaid.com/docs/none/>.*/
    pub fn asset_report_audit_copy_pdf_get(
        &self,
        audit_copy_token: &str,
    ) -> FluentRequest<'_, AssetReportAuditCopyPdfGetRequest> {
        FluentRequest {
            client: self,
            params: AssetReportAuditCopyPdfGetRequest {
                audit_copy_token: audit_copy_token.to_owned(),
                options: None,
            },
        }
    }
}
