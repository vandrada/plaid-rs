#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::cra_credit_profile_report_get::CraCreditProfileReportGetRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let client_report_id = "your client report id";
    let consumer_report_permissible_purpose = ConsumerReportPermissiblePurpose::AccountReviewCredit;
    let inquiry_type = CraCreditProfileInquiryType::SoftInquiry;
    let report_type = CraCreditProfileReportType::Qualify;
    let user_id = "your user id";
    let version = CraCreditProfileReportVersion::V1;
    let response = client
        .cra_credit_profile_report_get(CraCreditProfileReportGetRequired {
            client_report_id,
            consumer_report_permissible_purpose,
            inquiry_type,
            report_type,
            user_id,
            version,
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
