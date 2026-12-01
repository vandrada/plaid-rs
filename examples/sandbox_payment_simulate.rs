#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let payment_id = "your payment id";
    let status = "your status";
    let webhook = "your webhook";
    let response = client
        .sandbox_payment_simulate(payment_id, status, webhook)
        .await
        .unwrap();
    println!("{:#?}", response);
}
