#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let identifier = "your identifier";
    let identifier_type = BetaIssuesV1MatchIdentifierType::ItemId;
    let response = client
        .beta_issues_v1_match(identifier, identifier_type)
        .await
        .unwrap();
    println!("{:#?}", response);
}
