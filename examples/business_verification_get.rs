#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let business_verification_id = "your business verification id";
    let response = client
        .business_verification_get(business_verification_id)
        .await
        .unwrap();
    println!("{:#?}", response);
}
