#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let consent_id = "your consent id";
    let initiator = FdxPartyType::DataAccessPlatform;
    let reason = FdxUpdateReason::BusinessRule;
    let response = client
        .fdx_consents_revoke(consent_id, initiator, reason)
        .other_reason("your other reason")
        .updated_time(chrono::Utc::now())
        .await
        .unwrap();
    println!("{:#?}", response);
}
