#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let customer_id = "your customer id";
    let response = client
        .fdx_consents_list(customer_id)
        .status(FdxConsentGrantStatus::Active)
        .await
        .unwrap();
    println!("{:#?}", response);
}
