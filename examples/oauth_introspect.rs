#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let token = "your token";
    let response = client
        .oauth_introspect(token)
        .client_secret("your client secret")
        .await
        .unwrap();
    println!("{:#?}", response);
}
