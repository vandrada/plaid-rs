#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .payment_initiation_recipient_list()
        .count(1)
        .cursor("your cursor")
        .await
        .unwrap();
    println!("{:#?}", response);
}
