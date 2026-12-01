#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let reason_code = ProductsTerminateReasonCode::FraudFirstParty;
    let user_id = "your user id";
    let response = client
        .user_products_terminate(reason_code, user_id)
        .reason_note("your reason note")
        .await
        .unwrap();
    println!("{:#?}", response);
}
