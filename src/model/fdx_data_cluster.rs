use serde::{Serialize, Deserialize};
///Name of a cluster of data elements permissioned by a consent grant.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FdxDataCluster {
    #[serde(rename = "ACCOUNT_BASIC")]
    AccountBasic,
    #[serde(rename = "ACCOUNT_DETAILED")]
    AccountDetailed,
    #[serde(rename = "ACCOUNT_PAYMENTS")]
    AccountPayments,
    #[serde(rename = "BILLS")]
    Bills,
    #[serde(rename = "CUSTOMER_CONTACT")]
    CustomerContact,
    #[serde(rename = "CUSTOMER_PERSONAL")]
    CustomerPersonal,
    #[serde(rename = "IMAGES")]
    Images,
    #[serde(rename = "INVESTMENTS")]
    Investments,
    #[serde(rename = "NOTIFICATIONS")]
    Notifications,
    #[serde(rename = "PAYMENT_SUPPORT")]
    PaymentSupport,
    #[serde(rename = "REWARDS")]
    Rewards,
    #[serde(rename = "STATEMENTS")]
    Statements,
    #[serde(rename = "TAX")]
    Tax,
    #[serde(rename = "TRANSACTIONS")]
    Transactions,
    #[serde(rename = "BALANCES")]
    Balances,
    #[serde(rename = "SCHEDULED_PAYMENTS")]
    ScheduledPayments,
}
