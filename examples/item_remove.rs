#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let response = client
        .item_remove(access_token)
        .reason_code(ItemRemoveReasonCode::FraudFirstParty)
        .reason_note("your reason note")
        .await
        .unwrap();
    println!("{:#?}", response);
}
