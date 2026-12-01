#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_base_report_get()
        .consumer_report_permissible_purpose(
            CraCheckReportPermissiblePurpose::AccountReviewCredit,
        )
        .item_ids(&["your item ids"])
        .report_id("your report id")
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_tier(CraUserTier(serde_json::json!({})))
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
