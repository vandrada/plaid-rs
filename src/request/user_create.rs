use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{ConsumerReportUserIdentity, ClientUserIdentity};
/**You should use this struct via [`PlaidClient::user_create`].

On request success, this will return a [`UserCreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserCreateRequest {
    pub plaid_new_user_api_enabled: Option<bool>,
    pub client_user_id: String,
    pub consumer_report_user_identity: Option<ConsumerReportUserIdentity>,
    pub end_customer: Option<String>,
    pub identity: Option<ClientUserIdentity>,
    pub with_upgraded_user: Option<bool>,
}
impl FluentRequest<'_, UserCreateRequest> {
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
    ///Set the value of the end_customer field.
    pub fn end_customer(mut self, end_customer: &str) -> Self {
        self.params.end_customer = Some(end_customer.to_owned());
        self
    }
    ///Set the value of the identity field.
    pub fn identity(mut self, identity: ClientUserIdentity) -> Self {
        self.params.identity = Some(identity);
        self
    }
    ///Set the value of the with_upgraded_user field.
    pub fn with_upgraded_user(mut self, with_upgraded_user: bool) -> Self {
        self.params.with_upgraded_user = Some(with_upgraded_user);
        self
    }
}
impl<'a> ::std::future::IntoFuture for FluentRequest<'a, UserCreateRequest> {
    type Output = httpclient::InMemoryResult<crate::model::UserCreateResponse>;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/user/create";
            let mut r = self.client.client.post(url);
            if let Some(ref unwrapped) = self.params.plaid_new_user_api_enabled {
                r = r.header("Plaid-New-User-API-Enabled", &unwrapped.to_string());
            }
            r = r
                .json(
                    serde_json::json!({ "client_user_id" : self.params.client_user_id }),
                );
            if let Some(ref unwrapped) = self.params.consumer_report_user_identity {
                r = r
                    .json(
                        serde_json::json!(
                            { "consumer_report_user_identity" : unwrapped }
                        ),
                    );
            }
            if let Some(ref unwrapped) = self.params.end_customer {
                r = r.json(serde_json::json!({ "end_customer" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.identity {
                r = r.json(serde_json::json!({ "identity" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.with_upgraded_user {
                r = r.json(serde_json::json!({ "with_upgraded_user" : unwrapped }));
            }
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Create user

For Plaid products and flows that use the user object, `/user/create` provides you a single token to access all data associated with the user. You must call this endpoint before calling `/link/token/create` if you are using any of the following: Plaid Check, Income Verification, Multi-Item Link, or Plaid Protect (Identity). If you are using Plaid Protect Link session scoring, you do not need to call `/user/create` first; Plaid will resolve or create the user when `user.client_user_id` is provided in `/link/token/create`.
For customers who began using this endpoint on or after December 10, 2025, this endpoint takes a `client_user_id` and an `identity` object and will return a `user_id`. For customers who began using it before that date, the endpoint takes a `client_user_id` and a `consumer_report_user_identity` object and will return a `user_token` and `user_id`. For more details, see [New User APIs](https://plaid.com/docs/api/users/user-apis).
In order to create a Plaid Check Consumer Report for a user, or to use Payment Initiation, Variable Recurring Payments, or Virtual Accounts, the `identity` (new) or `consumer_report_user_identity` (legacy) object must be present. If it is not provided during the `/user/create` call, it can be added later by calling `/user/update`.


When using Payment Initiation, Variable Recurring Payments, or Virtual Accounts, the `identity` object must contain a `name` and either an email address or a phone number.


In order to generate a Plaid Check Consumer Report, the following `identity` fields, at minimum, are required and must be non-empty: `name`, `date_of_birth`, `emails`, `phone_numbers`, and `addresses` (with at least one email, phone number, and address designated as `primary`). Plaid Check Consumer Reports can only be created for US-based users; the user's address country must be `US`. If creating a report for sharing with a GSE such as Fannie or Freddie, the user's full SSN must be provided via the `id_numbers` field. Providing at least a partial SSN is also strongly recommended for all use cases, since it improves the accuracy of matching user records during compliance processes such as file disclosure, dispute, or security freeze requests.


When using Plaid Protect, it is highly recommended that you provide an `identity` object to better identify and block fraud across your Link sessions.


Plaid will normalize identity fields before storing them and utilize the same identity across different user-based products.

See endpoint docs at <https://plaid.com/docs/api/users/#usercreate>.*/
    pub fn user_create(
        &self,
        client_user_id: &str,
    ) -> FluentRequest<'_, UserCreateRequest> {
        FluentRequest {
            client: self,
            params: UserCreateRequest {
                plaid_new_user_api_enabled: None,
                client_user_id: client_user_id.to_owned(),
                consumer_report_user_identity: None,
                end_customer: None,
                identity: None,
                with_upgraded_user: None,
            },
        }
    }
}
