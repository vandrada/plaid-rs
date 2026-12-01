use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::WebhookEventDeliveryStatus;
/**You should use this struct via [`PlaidClient::beta_webhook_events_list`].

On request success, this will return a [`BetaWebhookEventsListResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaWebhookEventsListRequest {
    pub count: Option<i64>,
    pub cursor: Option<String>,
    pub delivery_statuses: Option<Vec<WebhookEventDeliveryStatus>>,
    pub item_ids: Option<Vec<String>>,
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    pub webhook_codes: Option<Vec<String>>,
    pub webhook_types: Option<Vec<String>>,
}
impl FluentRequest<'_, BetaWebhookEventsListRequest> {
    ///Set the value of the count field.
    pub fn count(mut self, count: i64) -> Self {
        self.params.count = Some(count);
        self
    }
    ///Set the value of the cursor field.
    pub fn cursor(mut self, cursor: &str) -> Self {
        self.params.cursor = Some(cursor.to_owned());
        self
    }
    ///Set the value of the delivery_statuses field.
    pub fn delivery_statuses(
        mut self,
        delivery_statuses: Vec<WebhookEventDeliveryStatus>,
    ) -> Self {
        self.params.delivery_statuses = Some(delivery_statuses);
        self
    }
    ///Set the value of the item_ids field.
    pub fn item_ids(
        mut self,
        item_ids: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.params.item_ids = Some(
            item_ids.into_iter().map(|s| s.as_ref().to_owned()).collect(),
        );
        self
    }
    ///Set the value of the start_time field.
    pub fn start_time(mut self, start_time: chrono::DateTime<chrono::Utc>) -> Self {
        self.params.start_time = Some(start_time);
        self
    }
    ///Set the value of the webhook_codes field.
    pub fn webhook_codes(
        mut self,
        webhook_codes: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.params.webhook_codes = Some(
            webhook_codes.into_iter().map(|s| s.as_ref().to_owned()).collect(),
        );
        self
    }
    ///Set the value of the webhook_types field.
    pub fn webhook_types(
        mut self,
        webhook_types: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.params.webhook_types = Some(
            webhook_types.into_iter().map(|s| s.as_ref().to_owned()).collect(),
        );
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, BetaWebhookEventsListRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaWebhookEventsListResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/webhook_events/list";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.count {
                r = r.json(serde_json::json!({ "count" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.cursor {
                r = r.json(serde_json::json!({ "cursor" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.delivery_statuses {
                r = r.json(serde_json::json!({ "delivery_statuses" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.item_ids {
                r = r.json(serde_json::json!({ "item_ids" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.start_time {
                r = r.json(serde_json::json!({ "start_time" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.webhook_codes {
                r = r.json(serde_json::json!({ "webhook_codes" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.webhook_types {
                r = r.json(serde_json::json!({ "webhook_types" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**List webhook events

`/beta/webhook_events/list` returns the webhooks Plaid sent to your account in the last 7 days, including webhooks that weren't delivered. Use it to recover webhooks your endpoint missed. Events are returned oldest first.

`TRANSACTIONS` webhooks are not included. To recover Transactions updates, use [`/transactions/sync`](https://plaid.com/docs/api/products/transactions/#transactionssync).

To page through events, omit `cursor` on your first request, then pass the previous response's `next_cursor` on each later request. Store `next_cursor` even when `has_more` is `false`, so your next poll returns only newer events.

Filters are optional. An event matches a filter if it matches any of the filter's values, and must match every filter you provide.

Events older than 7 days are not retained. If your cursor or `start_time` is older than that, the request fails with `WEBHOOK_EVENTS_CURSOR_EXPIRED` or `WEBHOOK_EVENTS_START_TIME_OUT_OF_RANGE`.

This endpoint is in beta and may change in backwards-incompatible ways. Send feedback to building@plaid.com.

See endpoint docs at <https://plaid.com/docs/api/webhooks/webhook-events/#betawebhook_eventslist>.*/
    pub fn beta_webhook_events_list(
        &self,
    ) -> FluentRequest<'_, BetaWebhookEventsListRequest> {
        FluentRequest {
            client: self,
            params: BetaWebhookEventsListRequest {
                count: None,
                cursor: None,
                delivery_statuses: None,
                item_ids: None,
                start_time: None,
                webhook_codes: None,
                webhook_types: None,
            },
        }
    }
}
