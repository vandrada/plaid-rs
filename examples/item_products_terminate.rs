#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let access_token = "your access token";
    let reason_code = ProductsTerminateReasonCode::FraudFirstParty;
    let response = client
        .item_products_terminate(access_token, reason_code)
        .reason_note("your reason note")
        .await
        .unwrap();
    println!("{:#?}", response);
}
