#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let webhook_code = "your webhook code";
    let response = client
        .sandbox_item_fire_webhook(access_token, webhook_code)
        .options(SandboxItemFireWebhookRequestOptions {
            new_transactions: Some(1),
        })
        .webhook_type(WebhookType::Auth)
        .await
        .unwrap();
    println!("{:#?}", response);
}
