#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let application_id = "your application id";
    let customer_id = "your customer id";
    let response = client
        .sandbox_fdx_consent_seed(application_id, customer_id)
        .consent_id("your consent id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
