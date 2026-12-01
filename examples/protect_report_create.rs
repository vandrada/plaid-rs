#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let report_confidence = ProtectReportConfidence::Confirmed;
    let report_source = ProtectReportSource::InternalReview;
    let report_type = ProtectReportType::UserAccountTakeover;
    let response = client
        .protect_report_create(report_confidence, report_source, report_type)
        .ach_return_code("your ach return code")
        .bank_account(ProtectBankAccount {
            account_id: Some("your account id".to_owned()),
            account_number: Some("your account number".to_owned()),
            routing_number: Some("your routing number".to_owned()),
        })
        .client_user_id("your client user id")
        .incident_event(ProtectIncidentEvent {
            access_token: Some("your access token".to_owned()),
            amount: Some(ProtectIncidentAmount {
                iso_currency_code: Some("your iso currency code".to_owned()),
                value: 1.0,
            }),
            idv_session_id: Some("your idv session id".to_owned()),
            internal_reference: Some("your internal reference".to_owned()),
            item_id: Some("your item id".to_owned()),
            link_session_id: Some("your link session id".to_owned()),
            protect_event_id: Some("your protect event id".to_owned()),
            signal_client_transaction_id: Some(
                "your signal client transaction id".to_owned(),
            ),
            time: Some(chrono::Utc::now()),
        })
        .notes("your notes")
        .user_id("your user id")
        .await
        .unwrap();
    println!("{:#?}", response);
}
