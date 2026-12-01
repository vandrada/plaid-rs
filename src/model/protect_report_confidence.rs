use serde::{Serialize, Deserialize};
/**The confidence level of the incident report.
`CONFIRMED` indicates the incident has been verified and definitively occurred.

`SUSPECTED` indicates the incident is believed to have occurred but has not been fully verified.*/
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ProtectReportConfidence {
    #[serde(rename = "CONFIRMED")]
    Confirmed,
    #[serde(rename = "SUSPECTED")]
    Suspected,
}
