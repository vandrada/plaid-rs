use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{SandboxUserFireWebhookCode, SandboxUserFireWebhookType};
/**You should use this struct via [`PlaidClient::sandbox_user_fire_webhook`].

On request success, this will return a [`SandboxUserFireWebhookResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxUserFireWebhookRequest {
    pub user_id: Option<String>,
    pub user_token: Option<String>,
    pub webhook: String,
    pub webhook_code: SandboxUserFireWebhookCode,
    pub webhook_type: SandboxUserFireWebhookType,
}
impl FluentRequest<'_, SandboxUserFireWebhookRequest> {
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
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, SandboxUserFireWebhookRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxUserFireWebhookResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/user/fire_webhook";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.user_id {
                r = r.json(serde_json::json!({ "user_id" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.user_token {
                r = r.json(serde_json::json!({ "user_token" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "webhook" : self.params.webhook }));
            r = r.json(serde_json::json!({ "webhook_code" : self.params.webhook_code }));
            r = r.json(serde_json::json!({ "webhook_type" : self.params.webhook_type }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Fire a test user webhook

`/sandbox/user/fire_webhook` functions the same as `/sandbox/item/fire_webhook`, but fires webhooks associated with a user rather than an Item. This endpoint can trigger the following webhooks:

`USER_CHECK_REPORT_READY`: Fired when a Check Report is ready to be retrieved.

`USER_CHECK_REPORT_FAILED`: Fired when a Check Report has failed to generate.

`CHECK_REPORT_READY` / `CHECK_REPORT_FAILED`: The equivalents of the above for integrations that predate the [New User APIs](https://plaid.com/docs/api/users/user-apis).

Note that this endpoint is provided for developer ease-of-use and is not required for testing webhooks; webhooks will also fire in Sandbox under the same conditions that they would in Production.

See endpoint docs at <https://plaid.com/docs/api/sandbox/#sandboxuserfire_webhook>.*/
    pub fn sandbox_user_fire_webhook(
        &self,
        webhook: &str,
        webhook_code: SandboxUserFireWebhookCode,
        webhook_type: SandboxUserFireWebhookType,
    ) -> FluentRequest<'_, SandboxUserFireWebhookRequest> {
        FluentRequest {
            client: self,
            params: SandboxUserFireWebhookRequest {
                user_id: None,
                user_token: None,
                webhook: webhook.to_owned(),
                webhook_code,
                webhook_type,
            },
        }
    }
}
