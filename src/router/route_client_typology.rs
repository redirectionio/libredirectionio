use std::collections::BTreeMap;

use serde::Serialize;

use crate::api::ClientTypologyConstraint;

/// The score of each client typology of a request, on 0..=255.
pub type ClientTypologyScores = BTreeMap<String, u8>;

#[derive(Clone, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum RouteClientTypology {
    GreaterThan {
        typology: String,
        score: u8,
    },
    LowerThan {
        typology: String,
        score: u8,
    },
    /// A constraint this version does not understand: the rule never matches rather than matching
    /// every request.
    Unsupported,
}

impl RouteClientTypology {
    pub fn from_constraint(constraint: &ClientTypologyConstraint) -> Self {
        match constraint {
            ClientTypologyConstraint::GreaterThan { typology, score } => Self::GreaterThan {
                typology: typology.clone(),
                score: *score,
            },
            ClientTypologyConstraint::LowerThan { typology, score } => Self::LowerThan {
                typology: typology.clone(),
                score: *score,
            },
            ClientTypologyConstraint::Other(_) => Self::Unsupported,
        }
    }

    /// A typology without a score never matches.
    pub fn match_scores(&self, scores: &ClientTypologyScores) -> bool {
        match self {
            Self::GreaterThan {
                typology,
                score: threshold,
            } => scores.get(typology).is_some_and(|score| score > threshold),
            Self::LowerThan {
                typology,
                score: threshold,
            } => scores.get(typology).is_some_and(|score| score < threshold),
            Self::Unsupported => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::Rule,
        http::{ClientTypologyEnrichment, Enrichment, Request},
        router::Router,
    };

    fn router(client_typology: &str) -> Router<Rule> {
        let mut router = Router::<Rule>::default();

        for (id, path, source) in [
            ("typology", "/page", format!(r#","client_typology":{client_typology}"#)),
            ("plain", "/other", String::new()),
        ] {
            router.insert(
                Rule::from_json(&format!(
                    r#"{{"id":"{id}","rank":0,"source":{{"path":"{path}"{source}}},"target":null,"status_code":403,"body_filters":null,"header_filters":null}}"#
                ))
                .unwrap(),
            );
        }

        router
    }

    fn request(score: Option<u8>) -> Request {
        let mut request: Request = "/page".parse().unwrap();
        request.enrichment = score.map(|score| Enrichment {
            client_typology: Some(ClientTypologyEnrichment {
                scores: ClientTypologyScores::from([("ai_crawler".to_string(), score)]),
                ..Default::default()
            }),
        });

        request
    }

    #[test]
    fn a_rule_matches_on_the_scores_the_host_gives() {
        let router = router(r#"[{"greater_than": {"typology": "ai_crawler", "score": 178}}]"#);

        assert_eq!(router.match_request(&request(Some(200))).len(), 1);
        assert!(router.match_request(&request(Some(100))).is_empty());
        assert!(router.match_request(&request(None)).is_empty());
        assert_eq!(router.match_request(&"/other".parse().unwrap()).len(), 1);
    }

    #[test]
    fn an_example_gives_the_scores_of_its_request() {
        let router = router(r#"[{"greater_than": {"typology": "ai_crawler", "score": 178}}]"#);
        let example = |scores: Option<ClientTypologyScores>| {
            let example: crate::api::Example = serde_json::from_value(serde_json::json!({
                "url": "/page",
                "method": null,
                "ip_address": null,
                "response_status_code": null,
                "must_match": true,
                "unit_ids_applied": null,
                "client_typology": scores,
            }))
            .unwrap();

            Request::from_example(&router.config, &example).unwrap()
        };

        assert_eq!(
            router.match_request(&example(Some([("ai_crawler".to_string(), 200)].into()))).len(),
            1
        );
        assert!(
            router
                .match_request(&example(Some([("ai_crawler".to_string(), 100)].into())))
                .is_empty()
        );
        assert!(router.match_request(&example(None)).is_empty());
    }

    #[test]
    fn the_trace_tells_which_constraint_failed() {
        let router =
            router(r#"[{"lower_than": {"typology": "ai_crawler", "score": 50}}, {"greater_than": {"typology": "human", "score": 10}}]"#);

        let trace = serde_json::to_value(router.get_trace(&request(Some(200)))).unwrap();
        let group = trace["traces"].as_array().unwrap().iter().find_map(find_group).unwrap();

        assert_eq!(trace["final_route"], serde_json::Value::Null);
        assert_eq!(group["matched"], false);
        assert_eq!(
            group["conditions"],
            serde_json::json!([
                {"result": false, "condition": {"type": "lower_than", "typology": "ai_crawler", "score": 50}},
                {"result": null, "condition": {"type": "greater_than", "typology": "human", "score": 10}},
            ])
        );
    }

    fn find_group(trace: &serde_json::Value) -> Option<serde_json::Value> {
        if trace["type"] == "client_typology_group" {
            return Some(trace.clone());
        }

        trace["children"].as_array()?.iter().find_map(find_group)
    }

    fn constraint(json: &str) -> RouteClientTypology {
        RouteClientTypology::from_constraint(&serde_json::from_str(json).unwrap())
    }

    #[test]
    fn it_compares_the_score_of_a_typology_strictly() {
        let scores = ClientTypologyScores::from([("ai_crawler".to_string(), 200)]);

        assert!(constraint(r#"{"greater_than": {"typology": "ai_crawler", "score": 199}}"#).match_scores(&scores));
        assert!(!constraint(r#"{"greater_than": {"typology": "ai_crawler", "score": 200}}"#).match_scores(&scores));
        assert!(constraint(r#"{"lower_than": {"typology": "ai_crawler", "score": 201}}"#).match_scores(&scores));
        assert!(!constraint(r#"{"lower_than": {"typology": "ai_crawler", "score": 200}}"#).match_scores(&scores));
    }

    #[test]
    fn it_never_matches_without_a_score() {
        assert!(!constraint(r#"{"lower_than": {"typology": "human", "score": 255}}"#).match_scores(&ClientTypologyScores::new()));
    }

    #[test]
    fn it_never_matches_a_constraint_it_does_not_understand() {
        let scores = ClientTypologyScores::from([("human".to_string(), 255)]);

        assert_eq!(
            constraint(r#"{"between": {"typology": "human", "min": 0, "max": 255}}"#),
            RouteClientTypology::Unsupported
        );
        assert!(!constraint(r#"{"between": {"typology": "human", "min": 0, "max": 255}}"#).match_scores(&scores));
    }
}
