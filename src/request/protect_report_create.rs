use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    ProtectBankAccount, ProtectIncidentEvent, ProtectReportConfidence,
    ProtectReportSource, ProtectReportType,
};
/**You should use this struct via [`PlaidClient::protect_report_create`].

On request success, this will return a [`ProtectReportCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectReportCreateRequest {
    pub ach_return_code: Option<String>,
    pub bank_account: Option<ProtectBankAccount>,
    pub client_user_id: Option<String>,
    pub incident_event: Option<ProtectIncidentEvent>,
    pub notes: Option<String>,
    pub report_confidence: ProtectReportConfidence,
    pub report_source: ProtectReportSource,
    pub report_type: ProtectReportType,
    pub user_id: Option<String>,
}
impl FluentRequest<'_, ProtectReportCreateRequest> {
    ///Set the value of the ach_return_code field.
    pub fn ach_return_code(mut self, ach_return_code: &str) -> Self {
        self.params.ach_return_code = Some(ach_return_code.to_owned());
        self
    }
    ///Set the value of the bank_account field.
    pub fn bank_account(mut self, bank_account: ProtectBankAccount) -> Self {
        self.params.bank_account = Some(bank_account);
        self
    }
    ///Set the value of the client_user_id field.
    pub fn client_user_id(mut self, client_user_id: &str) -> Self {
        self.params.client_user_id = Some(client_user_id.to_owned());
        self
    }
    ///Set the value of the incident_event field.
    pub fn incident_event(mut self, incident_event: ProtectIncidentEvent) -> Self {
        self.params.incident_event = Some(incident_event);
        self
    }
    ///Set the value of the notes field.
    pub fn notes(mut self, notes: &str) -> Self {
        self.params.notes = Some(notes.to_owned());
        self
    }
    ///Set the value of the user_id field.
    pub fn user_id(mut self, user_id: &str) -> Self {
        self.params.user_id = Some(user_id.to_owned());
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, ProtectReportCreateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::ProtectReportCreateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/protect/report/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.ach_return_code {
                r = r.json(serde_json::json!({ "ach_return_code" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.bank_account {
                r = r.json(serde_json::json!({ "bank_account" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.client_user_id {
                r = r.json(serde_json::json!({ "client_user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.incident_event {
                r = r.json(serde_json::json!({ "incident_event" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.notes {
                r = r.json(serde_json::json!({ "notes" : unwrapped }));
            }
            r = r
                .json(
                    serde_json::json!(
                        { "report_confidence" : self.params.report_confidence }
                    ),
                );
            r = r
                .json(
                    serde_json::json!({ "report_source" : self.params.report_source }),
                );
            r = r.json(serde_json::json!({ "report_type" : self.params.report_type }));
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create a Protect report

Use this endpoint to create a Protect report to document fraud incidents, investigation outcomes, or other risk events. This endpoint allows you to report various types of incidents including account takeovers, identity fraud, unauthorized transactions, and other security events. The reported data helps improve fraud detection models and provides valuable feedback to enhance the overall security of the Plaid network.

Reports can be created for confirmed incidents that have been fully investigated, or for suspected incidents that require further review. You can associate reports with specific users, sessions, or transactions to provide comprehensive context about the incident. Each report must include `user_id`, `client_user_id`, or an `incident_event` with at least one supported identifier: `link_session_id`, `idv_session_id`, `protect_event_id`, `signal_client_transaction_id`, or `access_token`. Context fields such as `internal_reference`, `time`, `amount`, and `bank_account` do not satisfy this identifier requirement.

See endpoint docs at <https://plaid.com/docs/api/products/protect/#protectreportcreate>.*/
    pub fn protect_report_create(
        &self,
        report_confidence: ProtectReportConfidence,
        report_source: ProtectReportSource,
        report_type: ProtectReportType,
    ) -> FluentRequest<'_, ProtectReportCreateRequest> {
        FluentRequest {
            client: self,
            params: ProtectReportCreateRequest {
                ach_return_code: None,
                bank_account: None,
                client_user_id: None,
                incident_event: None,
                notes: None,
                report_confidence,
                report_source,
                report_type,
                user_id: None,
            },
        }
    }
}
