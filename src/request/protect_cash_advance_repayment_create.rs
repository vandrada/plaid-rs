use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{CashAdvanceRepayment, CashAdvanceRepaymentStatus, ProtectUser};
/**You should use this struct via [`PlaidClient::protect_cash_advance_repayment_create`].

On request success, this will return a [`ProtectCashAdvanceRepaymentCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectCashAdvanceRepaymentCreateRequest {
    pub client_advance_id: String,
    pub repayment: CashAdvanceRepayment,
    pub repayment_time: Option<chrono::DateTime<chrono::Utc>>,
    pub status: CashAdvanceRepaymentStatus,
    pub user: ProtectUser,
}
pub struct ProtectCashAdvanceRepaymentCreateRequired<'a> {
    pub client_advance_id: &'a str,
    pub repayment: CashAdvanceRepayment,
    pub status: CashAdvanceRepaymentStatus,
    pub user: ProtectUser,
}
impl FluentRequest<'_, ProtectCashAdvanceRepaymentCreateRequest> {
    ///Set the value of the repayment_time field.
    pub fn repayment_time(
        mut self,
        repayment_time: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        self.params.repayment_time = Some(repayment_time);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProtectCashAdvanceRepaymentCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProtectCashAdvanceRepaymentCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/cash_advance/repayment/create";
            let mut r = self.client.client.post(url);
            r = r
                .json(
                    serde_json::json!(
                        { "client_advance_id" : self.params.client_advance_id }
                    ),
                );
            r = r.json(serde_json::json!({ "repayment" : self.params.repayment }));
            if let Some(ref unwrapped) = self.params.repayment_time {
                r = r.json(serde_json::json!({ "repayment_time" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "status" : self.params.status }));
            r = r.json(serde_json::json!({ "user" : self.params.user }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Record a cash advance repayment

Use this endpoint to record a cash-advance repayment as feedback. A repayment is a record paying back all or some of a previously-taken cash-advance.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectcashadvancerepaymentcreate>.*/
    pub fn protect_cash_advance_repayment_create(
        &self,
        args: ProtectCashAdvanceRepaymentCreateRequired,
    ) -> FluentRequest<'_, ProtectCashAdvanceRepaymentCreateRequest> {
        FluentRequest {
            client: self,
            params: ProtectCashAdvanceRepaymentCreateRequest {
                client_advance_id: args.client_advance_id.to_owned(),
                repayment: args.repayment,
                repayment_time: None,
                status: args.status,
                user: args.user,
            },
        }
    }
}
