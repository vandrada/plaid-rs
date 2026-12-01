use crate::FluentRequest;
use serde::{Serialize, Deserialize};
use httpclient::InMemoryResponseExt;
use crate::model::{
    PartnerEndCustomerAddress, PartnerEndCustomerBankAddendumAcceptance,
    PartnerEndCustomerBillingContact, PartnerEndCustomerCustomerSupportInfo, Products,
    PartnerEndCustomerQuestionnaires, PartnerEndCustomerTechnicalContact,
};
/**You should use this struct via [`PlaidClient::beta_partner_customer_v1_create`].

On request success, this will return a [`BetaPartnerCustomerV1CreateResponse`].*/
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BetaPartnerCustomerV1CreateRequest {
    pub address: PartnerEndCustomerAddress,
    pub application_name: String,
    pub bank_addendum_acceptance: Option<PartnerEndCustomerBankAddendumAcceptance>,
    pub billing_contact: Option<PartnerEndCustomerBillingContact>,
    pub client_id: Option<String>,
    pub company_name: String,
    pub create_link_customization: Option<bool>,
    pub customer_support_info: PartnerEndCustomerCustomerSupportInfo,
    pub is_diligence_attested: Option<bool>,
    pub legal_entity_name: Option<String>,
    pub logo: Option<String>,
    pub products: Option<Vec<Products>>,
    pub questionnaires: Option<PartnerEndCustomerQuestionnaires>,
    pub redirect_uris: Option<Vec<String>>,
    pub secret: Option<String>,
    pub technical_contact: Option<PartnerEndCustomerTechnicalContact>,
    pub website: String,
}
pub struct BetaPartnerCustomerV1CreateRequired<'a> {
    pub address: PartnerEndCustomerAddress,
    pub application_name: &'a str,
    pub company_name: &'a str,
    pub customer_support_info: PartnerEndCustomerCustomerSupportInfo,
    pub website: &'a str,
}
impl FluentRequest<'_, BetaPartnerCustomerV1CreateRequest> {
    ///Set the value of the bank_addendum_acceptance field.
    pub fn bank_addendum_acceptance(
        mut self,
        bank_addendum_acceptance: PartnerEndCustomerBankAddendumAcceptance,
    ) -> Self {
        self.params.bank_addendum_acceptance = Some(bank_addendum_acceptance);
        self
    }
    ///Set the value of the billing_contact field.
    pub fn billing_contact(
        mut self,
        billing_contact: PartnerEndCustomerBillingContact,
    ) -> Self {
        self.params.billing_contact = Some(billing_contact);
        self
    }
    ///Set the value of the client_id field.
    pub fn client_id(mut self, client_id: &str) -> Self {
        self.params.client_id = Some(client_id.to_owned());
        self
    }
    ///Set the value of the create_link_customization field.
    pub fn create_link_customization(mut self, create_link_customization: bool) -> Self {
        self.params.create_link_customization = Some(create_link_customization);
        self
    }
    ///Set the value of the is_diligence_attested field.
    pub fn is_diligence_attested(mut self, is_diligence_attested: bool) -> Self {
        self.params.is_diligence_attested = Some(is_diligence_attested);
        self
    }
    ///Set the value of the legal_entity_name field.
    pub fn legal_entity_name(mut self, legal_entity_name: &str) -> Self {
        self.params.legal_entity_name = Some(legal_entity_name.to_owned());
        self
    }
    ///Set the value of the logo field.
    pub fn logo(mut self, logo: &str) -> Self {
        self.params.logo = Some(logo.to_owned());
        self
    }
    ///Set the value of the products field.
    pub fn products(mut self, products: Vec<Products>) -> Self {
        self.params.products = Some(products);
        self
    }
    ///Set the value of the questionnaires field.
    pub fn questionnaires(
        mut self,
        questionnaires: PartnerEndCustomerQuestionnaires,
    ) -> Self {
        self.params.questionnaires = Some(questionnaires);
        self
    }
    ///Set the value of the redirect_uris field.
    pub fn redirect_uris(
        mut self,
        redirect_uris: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.params.redirect_uris = Some(
            redirect_uris.into_iter().map(|s| s.as_ref().to_owned()).collect(),
        );
        self
    }
    ///Set the value of the secret field.
    pub fn secret(mut self, secret: &str) -> Self {
        self.params.secret = Some(secret.to_owned());
        self
    }
    ///Set the value of the technical_contact field.
    pub fn technical_contact(
        mut self,
        technical_contact: PartnerEndCustomerTechnicalContact,
    ) -> Self {
        self.params.technical_contact = Some(technical_contact);
        self
    }
}
impl<'a> ::std::future::IntoFuture
for FluentRequest<'a, BetaPartnerCustomerV1CreateRequest> {
    type Output = httpclient::InMemoryResult<
        crate::model::BetaPartnerCustomerV1CreateResponse,
    >;
    type IntoFuture = ::futures::future::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let url = "/beta/partner/customer/v1/create";
            let mut r = self.client.client.post(url);
            r = r.json(serde_json::json!({ "address" : self.params.address }));
            r = r
                .json(
                    serde_json::json!(
                        { "application_name" : self.params.application_name }
                    ),
                );
            if let Some(ref unwrapped) = self.params.bank_addendum_acceptance {
                r = r
                    .json(serde_json::json!({ "bank_addendum_acceptance" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.billing_contact {
                r = r.json(serde_json::json!({ "billing_contact" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.client_id {
                r = r.json(serde_json::json!({ "client_id" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "company_name" : self.params.company_name }));
            if let Some(ref unwrapped) = self.params.create_link_customization {
                r = r
                    .json(
                        serde_json::json!({ "create_link_customization" : unwrapped }),
                    );
            }
            r = r
                .json(
                    serde_json::json!(
                        { "customer_support_info" : self.params.customer_support_info }
                    ),
                );
            if let Some(ref unwrapped) = self.params.is_diligence_attested {
                r = r.json(serde_json::json!({ "is_diligence_attested" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.legal_entity_name {
                r = r.json(serde_json::json!({ "legal_entity_name" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.logo {
                r = r.json(serde_json::json!({ "logo" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.products {
                r = r.json(serde_json::json!({ "products" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.questionnaires {
                r = r.json(serde_json::json!({ "questionnaires" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.redirect_uris {
                r = r.json(serde_json::json!({ "redirect_uris" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.secret {
                r = r.json(serde_json::json!({ "secret" : unwrapped }));
            }
            if let Some(ref unwrapped) = self.params.technical_contact {
                r = r.json(serde_json::json!({ "technical_contact" : unwrapped }));
            }
            r = r.json(serde_json::json!({ "website" : self.params.website }));
            r = self.client.authenticate(r);
            let res = r.await?;
            res.json().map_err(Into::into)
        })
    }
}
impl crate::PlaidClient {
    /**Creates a new end customer for a Plaid reseller.

The `/beta/partner/customer/v1/create` endpoint creates a new end customer record. You can provide as much information as you have available. If any required information is missing for the products you intend to use, it will be listed in the `requirements_due` field of the response.

See endpoint docs at <https://plaid.com/docs/api/partner/#partnercustomercreate>.*/
    pub fn beta_partner_customer_v1_create(
        &self,
        args: BetaPartnerCustomerV1CreateRequired,
    ) -> FluentRequest<'_, BetaPartnerCustomerV1CreateRequest> {
        FluentRequest {
            client: self,
            params: BetaPartnerCustomerV1CreateRequest {
                address: args.address,
                application_name: args.application_name.to_owned(),
                bank_addendum_acceptance: None,
                billing_contact: None,
                client_id: None,
                company_name: args.company_name.to_owned(),
                create_link_customization: None,
                customer_support_info: args.customer_support_info,
                is_diligence_attested: None,
                legal_entity_name: None,
                logo: None,
                products: None,
                questionnaires: None,
                redirect_uris: None,
                secret: None,
                technical_contact: None,
                website: args.website.to_owned(),
            },
        }
    }
}
