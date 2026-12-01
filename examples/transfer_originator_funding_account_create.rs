#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let funding_account = TransferFundingAccountWithDisplayName {
    };
    let originator_client_id = "your originator client id";
    let response = client
        .transfer_originator_funding_account_create(
            funding_account,
            originator_client_id,
        )
        .await
        .unwrap();
    println!("{:#?}", response);
}
