#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let numbers = AuthVerifyRequestNumbers {
        ach: AuthVerifyNumbersAch {
            account: "your account".to_owned(),
            routing: "your routing".to_owned(),
        },
    };
    let response = client
        .auth_verify(numbers)
        .legal_name("your legal name")
        .await
        .unwrap();
    println!("{:#?}", response);
}
