#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .sandbox_cra_cashflow_updates_update()
        .user_id("your user id")
        .user_token("your user token")
        .webhook_codes(vec![CashFlowUpdatesEventWebhookCodes::LargeDepositDetected])
        .await
        .unwrap();
    println!("{:#?}", response);
}
