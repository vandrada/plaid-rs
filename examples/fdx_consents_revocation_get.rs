#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consent_id = "your consent id";
    let response = client.fdx_consents_revocation_get(consent_id).await.unwrap();
    println!("{:#?}", response);
}
