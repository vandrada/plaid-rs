use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CashAdvanceFeedbackType;
/**You should use this struct via [`PlaidClient::protect_cash_advance_feedback_upload`].

On request success, this will return a [`ProtectCashAdvanceFeedbackUploadResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectCashAdvanceFeedbackUploadRequest {
    pub feedback_type: CashAdvanceFeedbackType,
    pub file: String,
}
impl FluentRequest<'_, ProtectCashAdvanceFeedbackUploadRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProtectCashAdvanceFeedbackUploadRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProtectCashAdvanceFeedbackUploadResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/cash_advance/feedback/upload";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!({ "feedback_type" : self.params.feedback_type }),
                );
            r = r.json(serde_json::json!({ "file" : self.params.file }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Upload a file of cash advance feedback

Upload a CSV file of cash advance decision or repayment feedback. Each row is equivalent to one call to `/protect/cash_advance/decision/create` or `/protect/cash_advance/repayment/create`. Send the request as `multipart/form-data` with `client_id` and `secret` in the `PLAID-CLIENT-ID` and `PLAID-SECRET` headers. The file is accepted for asynchronous processing; the response contains a `request_id` and an `upload_id` that identifies the upload.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectcashadvancefeedbackupload>.*/
    pub fn protect_cash_advance_feedback_upload(
        &self,
        feedback_type: CashAdvanceFeedbackType,
        file: &str,
    ) -> FluentRequest<'_, ProtectCashAdvanceFeedbackUploadRequest> {
        FluentRequest {
            client: self,
            params: ProtectCashAdvanceFeedbackUploadRequest {
                feedback_type,
                file: file.to_owned(),
            },
        }
    }
}
