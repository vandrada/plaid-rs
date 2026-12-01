use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CreditBankStatementsUploadsGetRequestOptions;
/**You should use this struct via [`PlaidClient::credit_bank_statements_uploads_get`].

On request success, this will return a [`CreditBankStatementsUploadsGetResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditBankStatementsUploadsGetRequest {
    pub options: Option<CreditBankStatementsUploadsGetRequestOptions>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, CreditBankStatementsUploadsGetRequest> {
    ///Set the value of the options field.
    pub fn options(
        mut self,
        options: CreditBankStatementsUploadsGetRequestOptions,
    ) -> Self {
        self.params.options = Some(options);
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
for FluentRequest<'a, CreditBankStatementsUploadsGetRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CreditBankStatementsUploadsGetResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/credit/bank_statements/uploads/get";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.options {
                r = r.json(serde_json::json!({ "options" : unwrapped }));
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
    /**Retrieve data for a user's uploaded bank statements

`/credit/bank_statements/uploads/get` returns parsed data from bank statements uploaded by users as part of the Document Income flow. If your account is not enabled for Document Parsing, contact your account manager to request access.

See endpoint docs at <https://plaid.com/docs/api/products/income/#creditbank_statementsuploadsget>.*/
    pub fn credit_bank_statements_uploads_get(
        &self,
    ) -> FluentRequest<'_, CreditBankStatementsUploadsGetRequest> {
        FluentRequest {
            client: self,
            params: CreditBankStatementsUploadsGetRequest {
                options: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
