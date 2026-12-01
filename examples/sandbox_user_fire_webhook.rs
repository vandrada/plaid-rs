#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let webhook = "your webhook";
    let webhook_code = SandboxUserFireWebhookCode::UserCheckReportReady;
    let webhook_type = SandboxUserFireWebhookType::CheckReport;
    let response = client
        .sandbox_user_fire_webhook(webhook, webhook_code, webhook_type)
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
