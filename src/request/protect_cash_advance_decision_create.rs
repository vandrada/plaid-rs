use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    CashAdvanceType, CashAdvanceInfo, CashAdvanceDecisionOutcome, ProtectUser,
};
/**You should use this struct via [`PlaidClient::protect_cash_advance_decision_create`].

On request success, this will return a [`ProtectCashAdvanceDecisionCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectCashAdvanceDecisionCreateRequest {
    pub advance_type: Option<CashAdvanceType>,
    pub cash_advance: Option<CashAdvanceInfo>,
    pub client_advance_id: Option<String>,
    pub decision: CashAdvanceDecisionOutcome,
    pub decision_time: chrono::DateTime<chrono::Utc>,
    pub is_taken: Option<bool>,
    pub previous_advance_count: Option<i64>,
    pub user: ProtectUser,
}
impl FluentRequest<'_, ProtectCashAdvanceDecisionCreateRequest> {
    ///Set the value of the advance_type field.
    pub fn advance_type(mut self, advance_type: CashAdvanceType) -> Self {
        self.params.advance_type = Some(advance_type);
        self
    }
    ///Set the value of the cash_advance field.
    pub fn cash_advance(mut self, cash_advance: CashAdvanceInfo) -> Self {
        self.params.cash_advance = Some(cash_advance);
        self
    }
    ///Set the value of the client_advance_id field.
    pub fn client_advance_id(mut self, client_advance_id: &str) -> Self {
        self.params.client_advance_id = Some(client_advance_id.to_owned());
        self
    }
    ///Set the value of the is_taken field.
    pub fn is_taken(mut self, is_taken: bool) -> Self {
        self.params.is_taken = Some(is_taken);
        self
    }
    ///Set the value of the previous_advance_count field.
    pub fn previous_advance_count(mut self, previous_advance_count: i64) -> Self {
        self.params.previous_advance_count = Some(previous_advance_count);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, ProtectCashAdvanceDecisionCreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::ProtectCashAdvanceDecisionCreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/cash_advance/decision/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.advance_type {
                r = r.json(serde_json::json!({ "advance_type" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.cash_advance {
                r = r.json(serde_json::json!({ "cash_advance" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.client_advance_id {
                r = r.json(serde_json::json!({ "client_advance_id" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "decision" : self.params.decision }));
            r = r
                .json(
                    serde_json::json!({ "decision_time" : self.params.decision_time }),
                );
            if let Some(ref unwrapped) = self.params.is_taken {
                r = r.json(serde_json::json!({ "is_taken" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.previous_advance_count {
                r = r.json(serde_json::json!({ "previous_advance_count" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "user" : self.params.user }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Record a cash advance decision

Use this endpoint to record a cash-advance decision as feedback. A decision is a determination of whether to approve a user's requested advance and on what terms.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectcashadvancedecisioncreate>.*/
    pub fn protect_cash_advance_decision_create(
        &self,
        decision: CashAdvanceDecisionOutcome,
        decision_time: chrono::DateTime<chrono::Utc>,
        user: ProtectUser,
    ) -> FluentRequest<'_, ProtectCashAdvanceDecisionCreateRequest> {
        FluentRequest {
            client: self,
            params: ProtectCashAdvanceDecisionCreateRequest {
                advance_type: None,
                cash_advance: None,
                client_advance_id: None,
                decision,
                decision_time,
                is_taken: None,
                previous_advance_count: None,
                user,
            },
        }
    }
}
