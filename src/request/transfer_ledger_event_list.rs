use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::LedgerEventSourceType;
/**You should use this struct via [`PlaidClient::transfer_ledger_event_list`].

On request success, this will return a [`TransferLedgerEventListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferLedgerEventListRequest {
    pub count: Option<i64>,
    pub end_date: Option<chrono::DateTime<chrono::Utc>>,
    pub ledger_event_id: Option<String>,
    pub ledger_id: Option<String>,
    pub offset: Option<i64>,
    pub originator_client_id: Option<String>,
    pub source_id: Option<String>,
    pub source_type: Option<LedgerEventSourceType>,
    pub start_date: Option<chrono::DateTime<chrono::Utc>>,
}
impl FluentRequest<'_, TransferLedgerEventListRequest> {
    ///Set the value of the count field.
    pub fn count(mut self, count: i64) -> Self {
        self.params.count = Some(count);
        self
    }
    ///Set the value of the end_date field.
    pub fn end_date(mut self, end_date: chrono::DateTime<chrono::Utc>) -> Self {
        self.params.end_date = Some(end_date);
        self
    }
    ///Set the value of the ledger_event_id field.
    pub fn ledger_event_id(mut self, ledger_event_id: &str) -> Self {
        self.params.ledger_event_id = Some(ledger_event_id.to_owned());
        self
    }
    ///Set the value of the ledger_id field.
    pub fn ledger_id(mut self, ledger_id: &str) -> Self {
        self.params.ledger_id = Some(ledger_id.to_owned());
        self
    }
    ///Set the value of the offset field.
    pub fn offset(mut self, offset: i64) -> Self {
        self.params.offset = Some(offset);
        self
    }
    ///Set the value of the originator_client_id field.
    pub fn originator_client_id(mut self, originator_client_id: &str) -> Self {
        self.params.originator_client_id = Some(originator_client_id.to_owned());
        self
    }
    ///Set the value of the source_id field.
    pub fn source_id(mut self, source_id: &str) -> Self {
        self.params.source_id = Some(source_id.to_owned());
        self
    }
    ///Set the value of the source_type field.
    pub fn source_type(mut self, source_type: LedgerEventSourceType) -> Self {
        self.params.source_type = Some(source_type);
        self
    }
    ///Set the value of the start_date field.
    pub fn start_date(mut self, start_date: chrono::DateTime<chrono::Utc>) -> Self {
        self.params.start_date = Some(start_date);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, TransferLedgerEventListRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::TransferLedgerEventListResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/transfer/ledger/event/list";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.count {
                r = r.json(serde_json::json!({ "count" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.end_date {
                r = r.json(serde_json::json!({ "end_date" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.ledger_event_id {
                r = r.json(serde_json::json!({ "ledger_event_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.ledger_id {
                r = r.json(serde_json::json!({ "ledger_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.offset {
                r = r.json(serde_json::json!({ "offset" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.originator_client_id {
                r = r.json(serde_json::json!({ "originator_client_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.source_id {
                r = r.json(serde_json::json!({ "source_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.source_type {
                r = r.json(serde_json::json!({ "source_type" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.start_date {
                r = r.json(serde_json::json!({ "start_date" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List transfer ledger events

Use the `/transfer/ledger/event/list` endpoint to get a list of ledger events for a specific ledger based on specified filter criteria.

See endpoint docs at <https://plaid.com/docs/api/products/transfer/ledger/#transferledgereventlist>.*/
    pub fn transfer_ledger_event_list(
        &self,
    ) -> FluentRequest<'_, TransferLedgerEventListRequest> {
        FluentRequest {
            client: self,
            params: TransferLedgerEventListRequest {
                count: None,
                end_date: None,
                ledger_event_id: None,
                ledger_id: None,
                offset: None,
                originator_client_id: None,
                source_id: None,
                source_type: None,
                start_date: None,
            },
        }
    }
}
