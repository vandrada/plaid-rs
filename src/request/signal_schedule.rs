use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::SignalScheduleDefaultPaymentMethod;
/**You should use this struct via [`PlaidClient::signal_schedule`].

On request success, this will return a [`SignalScheduleResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalScheduleRequest {
    pub access_token: String,
    pub account_id: String,
    pub amount: f64,
    pub client_transaction_id: String,
    pub default_payment_method: Option<SignalScheduleDefaultPaymentMethod>,
}
pub struct SignalScheduleRequired<'a> {
    pub access_token: &'a str,
    pub account_id: &'a str,
    pub amount: f64,
    pub client_transaction_id: &'a str,
}
impl FluentRequest<'_, SignalScheduleRequest> {
    ///Set the value of the default_payment_method field.
    pub fn default_payment_method(
        mut self,
        default_payment_method: SignalScheduleDefaultPaymentMethod,
    ) -> Self {
        self.params.default_payment_method = Some(default_payment_method);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, SignalScheduleRequest> {
    type Output = httpclient::InMemoryResult<crate::model::SignalScheduleResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/signal/schedule";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = r.json(serde_json::json!({ "account_id" : self.params.account_id }));
            r = r.json(serde_json::json!({ "amount" : self.params.amount }));
            r = r
                .json(
                    serde_json::json!(
                        { "client_transaction_id" : self.params.client_transaction_id }
                    ),
                );
            if let Some(ref unwrapped) = self.params.default_payment_method {
                r = r.json(serde_json::json!({ "default_payment_method" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Schedule a planned ACH transaction

Use `/signal/schedule` to schedule a planned ACH transaction.

See endpoint docs at <https://plaid.com/docsnone>.*/
    pub fn signal_schedule(
        &self,
        args: SignalScheduleRequired,
    ) -> FluentRequest<'_, SignalScheduleRequest> {
        FluentRequest {
            client: self,
            params: SignalScheduleRequest {
                access_token: args.access_token.to_owned(),
                account_id: args.account_id.to_owned(),
                amount: args.amount,
                client_transaction_id: args.client_transaction_id.to_owned(),
                default_payment_method: None,
            },
        }
    }
}
