#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let end_customer_client_id = "your end customer client id";
    let response = client
        .beta_partner_customer_v1_enable(end_customer_client_id)
        .products(vec![Products::Assets])
        .await
        .unwrap();
    println!("{:#?}", response);
}
