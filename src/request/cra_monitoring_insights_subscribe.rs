use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::CreditBankIncomeCategory;
/**You should use this struct via [`PlaidClient::cra_monitoring_insights_subscribe`].

On request success, this will return a [`CraMonitoringInsightsSubscribeResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraMonitoringInsightsSubscribeRequest {
    pub income_categories: Option<Vec<CreditBankIncomeCategory>>,
    pub item_id: Option<String>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
    pub webhook: String,
}
impl FluentRequest<'_, CraMonitoringInsightsSubscribeRequest> {
    ///Set the value of the income_categories field.
    pub fn income_categories(
        mut self,
        income_categories: Vec<CreditBankIncomeCategory>,
    ) -> Self {
        self.params.income_categories = Some(income_categories);
        self
    }
    ///Set the value of the item_id field.
    pub fn item_id(mut self, item_id: &str) -> Self {
        self.params.item_id = Some(item_id.to_owned());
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
for FluentRequest<'a, CraMonitoringInsightsSubscribeRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::CraMonitoringInsightsSubscribeResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/cra/monitoring_insights/subscribe";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.income_categories {
                r = r.json(serde_json::json!({ "income_categories" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.item_id {
                r = r.json(serde_json::json!({ "item_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "webhook" : self.params.webhook }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**(Legacy) Subscribe to Cash Flow Updates

This endpoint allows you to subscribe to insights for a user's linked CRA Item, which are updated between one and four times per day (best-effort). Only one Item per user may be subscribed. This endpoint is part of the legacy Cash Flow Updates product and is available only to integrations already using it; other integrations should use `/cra/servicing/subscription/create` instead.

See endpoint docs at <https://plaid.com/docs/api/products/check-legacy/#cramonitoring_insightssubscribe>.*/
    pub fn cra_monitoring_insights_subscribe(
        &self,
        webhook: &str,
    ) -> FluentRequest<'_, CraMonitoringInsightsSubscribeRequest> {
        FluentRequest {
            client: self,
            params: CraMonitoringInsightsSubscribeRequest {
                income_categories: None,
                item_id: None,
                user_id: None,
                user_token: None,
                webhook: webhook.to_owned(),
            },
        }
    }
}
