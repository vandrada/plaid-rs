#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let response = client
        .cra_check_report_verification_pdf_get()
        .hide_gse_details(true)
        .report_requested(serde_json::json!({}))
        .reports_requested(vec![CraCheckReportVerificationPdfReportType::Voa])
        .third_party_user_token("your third party user token")
        .user_id("your user id")
        .user_token("your user token")
        .await
        .unwrap();
    println!("{:#?}", response);
}
