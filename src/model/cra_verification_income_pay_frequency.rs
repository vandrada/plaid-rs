use serde::{Serialize, Deserialize};
/**The income pay frequency.

`WEEKLY`: Weekly pay frequency.

`BIWEEKLY`: Biweekly pay frequency.

`SEMI_MONTHLY`: Semi-monthly pay frequency.

`MONTHLY`: Monthly pay frequency.

`DAILY`: Daily pay frequency.

`UNKNOWN`: Pay frequency is unknown.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum CraVerificationIncomePayFrequency {
    #[serde(rename = "WEEKLY")]
    Weekly,
    #[serde(rename = "BIWEEKLY")]
    Biweekly,
    #[serde(rename = "SEMI_MONTHLY")]
    SemiMonthly,
    #[serde(rename = "MONTHLY")]
    Monthly,
    #[serde(rename = "DAILY")]
    Daily,
    #[serde(rename = "UNKNOWN")]
    Unknown,
}
