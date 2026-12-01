#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let user = NetworkStatusGetUser {
        phone_number: "your phone number".to_owned(),
    };
    let response = client
        .network_status_get(user)
        .template_id("your template id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
