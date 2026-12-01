use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{ConsumerReportUserIdentity, ClientUserIdentity};
/**You should use this struct via [`PlaidClient::user_update`].

On request success, this will return a [`UserUpdateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserUpdateRequest {
    pub plaid_new_user_api_enabled: Option<bool>,
    pub consumer_report_user_identity: Option<ConsumerReportUserIdentity>,
    pub identity: Option<ClientUserIdentity>,
    pub user_id: Option<String>,
    pub user_token: Option<String>,
}
impl FluentRequest<'_, UserUpdateRequest> {
    ///Set the value of the plaid_new_user_api_enabled field.
    pub fn plaid_new_user_api_enabled(
        mut self,
        plaid_new_user_api_enabled: bool,
    ) -> Self {
        self.params.plaid_new_user_api_enabled = Some(plaid_new_user_api_enabled);
        self
    }
    ///Set the value of the consumer_report_user_identity field.
    pub fn consumer_report_user_identity(
        mut self,
        consumer_report_user_identity: ConsumerReportUserIdentity,
    ) -> Self {
        self.params.consumer_report_user_identity = Some(consumer_report_user_identity);
        self
    }
    ///Set the value of the identity field.
    pub fn identity(mut self, identity: ClientUserIdentity) -> Self {
        self.params.identity = Some(identity);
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
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserUpdateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserUpdateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/update";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.plaid_new_user_api_enabled {
                r = r.header("Plaid-New-User-API-Enabled", &unwrapped.to_string());
            }
            if let Some(ref unwrapped) = self.params.consumer_report_user_identity {
                r = r
                    .json(
                        serde_json::json!(
                            { "consumer_report_user_identity" : unwrapped }
                        ),
                    );
            }
            if let Some(ref unwrapped) = self.params.identity {
                r = r.json(serde_json::json!({ "identity" : unwrapped }));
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
    /**Update user information

This endpoint updates user information for an existing `user_id` or `user_token`. If an existing `user_id` or `user_token` is missing fields required for a given use case (e.g. creating a Consumer Report) use `/user/update` to add values for those fields.

Identity updates use merge semantics: provided fields overwrite existing ones; omitted fields remain unchanged.

See endpoint docs at <https://plaid.com/docs/api/users/#userupdate>.*/
    pub fn user_update(&self) -> FluentRequest<'_, UserUpdateRequest> {
        FluentRequest {
            client: self,
            params: UserUpdateRequest {
                plaid_new_user_api_enabled: None,
                consumer_report_user_identity: None,
                identity: None,
                user_id: None,
                user_token: None,
            },
        }
    }
}
