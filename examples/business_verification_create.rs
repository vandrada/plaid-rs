#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let business = BusinessVerificationCreateRequestBusiness {
        address: RequestBusinessAddress {
            city: "your city".to_owned(),
            country: "your country".to_owned(),
            postal_code: Some("your postal code".to_owned()),
            region: Some("your region".to_owned()),
            street: "your street".to_owned(),
            street2: Some("your street 2".to_owned()),
        },
        alternative_name: Some("your alternative name".to_owned()),
        email_address: Some("your email address".to_owned()),
        name: "your name".to_owned(),
        officers: Some(vec![BusinessOfficer { name : "your name".to_owned() }]),
        phone_number: Some("your phone number".to_owned()),
        tin: Some("your tin".to_owned()),
        website: Some("your website".to_owned()),
    };
    let client_user_id = "your client user id";
    let response = client
        .business_verification_create(business, client_user_id)
        .options(BusinessVerificationCreateRequestOptions {
            include_industry_classification: Some(true),
            include_website_analysis: Some(true),
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
