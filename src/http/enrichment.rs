use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What the agent learns of a request when matching it: given back with the action, so that the
/// log of the request carries it.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Enrichment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_typology: Option<ClientTypologyEnrichment>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ClientTypologyEnrichment {
    /// The version of the model which scored the request.
    pub version: String,
    /// The hash of the artifact the model was read from.
    pub common: String,
    /// The typology the request is above the threshold of, if any.
    #[serde(default)]
    pub top: Option<String>,
    /// The score of each typology, on 0..=255.
    pub scores: BTreeMap<String, u8>,
}
