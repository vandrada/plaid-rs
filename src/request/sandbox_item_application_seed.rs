use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
/**You should use this struct via [`PlaidClient::sandbox_item_application_seed`].

On request success, this will return a [`SandboxItemApplicationSeedResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxItemApplicationSeedRequest {
    pub access_token: String,
    pub application_id: String,
}
impl FluentRequest<'_, SandboxItemApplicationSeedRequest> {}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, SandboxItemApplicationSeedRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::SandboxItemApplicationSeedResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/sandbox/item/application/seed";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "access_token" : self.params.access_token }));
            r = r
                .json(
                    serde_json::json!({ "application_id" : self.params.application_id }),
                );
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Seed a connected application for a Permissions Manager sandbox item

`/sandbox/item/application/seed` creates a test connected application on an existing Permissions Manager Item's login. The seeded application will appear in subsequent calls to `/item/application/list`.

The `access_token` must belong to a Permissions Manager Item created via `/item/import` in Sandbox. The `application_id` identifies the application to seed as a connected app. To disconnect a seeded application, use `/item/application/unlink`.*/
    pub fn sandbox_item_application_seed(
        &self,
        access_token: &str,
        application_id: &str,
    ) -> FluentRequest<'_, SandboxItemApplicationSeedRequest> {
        FluentRequest {
            client: self,
            params: SandboxItemApplicationSeedRequest {
                access_token: access_token.to_owned(),
                application_id: application_id.to_owned(),
            },
        }
    }
}
