use serde::{Deserialize, Serialize};

/// A rule matching only the requests whose client typology scores above, or below, a threshold.
/// Scores and thresholds are on 0..=255.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "snake_case")]
pub enum ClientTypologyConstraint {
    GreaterThan {
        typology: String,
        score: u8,
    },
    LowerThan {
        typology: String,
        score: u8,
    },
    #[serde(untagged)]
    Other(serde_json::Value),
}
