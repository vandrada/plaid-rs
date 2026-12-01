#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let subscription_id = "your subscription id";
    let response = client
        .sandbox_cra_servicing_simulate(subscription_id)
        .options(SandboxCraServicingSimulateRequestOptions {
            error_webhook_code: Some(
                SandboxCraServicingSimulateErrorWebhookCode::UserNotFound,
            ),
            transactions_end_date: Some(chrono::Utc::now().date_naive()),
        })
        .user_id("your user id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
