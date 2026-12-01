#![allow(unused_imports)]
use plaid::model::*;
use plaid::PlaidClient;
use plaid::request::beta_partner_customer_v_1_create::BetaPartnerCustomerV1CreateRequired;
#[tokio::main]
async fn main() {
    let client = PlaidClient::from_env();
    let address = PartnerEndCustomerAddress {
        city: Some("your city".to_owned()),
        country_code: Some("your country code".to_owned()),
        postal_code: Some("your postal code".to_owned()),
        region: Some("your region".to_owned()),
        street: Some("your street".to_owned()),
    };
    let application_name = "your application name";
    let company_name = "your company name";
    let customer_support_info = PartnerEndCustomerCustomerSupportInfo {
        contact_url: Some("your contact url".to_owned()),
        email: Some("your email".to_owned()),
        link_update_url: Some("your link update url".to_owned()),
        phone_number: Some("your phone number".to_owned()),
    };
    let website = "your website";
    let response = client
        .beta_partner_customer_v1_create(BetaPartnerCustomerV1CreateRequired {
            address,
            application_name,
            company_name,
            customer_support_info,
            website,
        })
        .bank_addendum_acceptance(PartnerEndCustomerBankAddendumAcceptance {
            customer_accepted: Some(true),
            customer_agreement_timestamp: Some(chrono::Utc::now()),
            customer_ip_address: Some("your customer ip address".to_owned()),
        })
        .billing_contact(PartnerEndCustomerBillingContact {
            email: Some("your email".to_owned()),
            family_name: Some("your family name".to_owned()),
            given_name: Some("your given name".to_owned()),
        })
        .client_id("your client id")
        .create_link_customization(true)
        .is_diligence_attested(true)
        .legal_entity_name("your legal entity name")
        .logo("your logo")
        .products(vec![Products::Assets])
        .questionnaires(PartnerEndCustomerQuestionnaires {
            cra: Some(PartnerEndCustomerCraQuestionnaire {
                is_technical_service_provider_involved: Some(true),
                is_third_party_involved: Some(true),
                purposes: Some(PartnerEndCustomerCraPurposes {
                    business_need_account_review: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    business_need_transaction: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    employment: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    extension_of_credit_or_account_review: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    insurance_underwriting: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    license_eligibility: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    risk_assessment: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                    written_instruction: Some(PartnerEndCustomerCraUseCases {
                        use_cases: Some(
                            vec![PartnerEndCustomerCraUseCase::CreditUnderwriting],
                        ),
                    }),
                }),
            }),
        })
        .redirect_uris(&["your redirect uris"])
        .secret("your secret")
        .technical_contact(PartnerEndCustomerTechnicalContact {
            email: Some("your email".to_owned()),
            family_name: Some("your family name".to_owned()),
            given_name: Some("your given name".to_owned()),
        })
        .await
        .unwrap();
    println!("{:#?}", response);
}
