use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

#[cfg(feature = "dot")]
use dot_graph::{Edge, Graph, Node};

use super::super::{
    Route, RouterConfig, Trace,
    request_matcher::PathAndQueryMatcher,
    route_client_typology::{ClientTypologyScores, RouteClientTypology},
    trace::{TraceInfo, TraceInfoClientTypologyCondition},
};
#[cfg(feature = "dot")]
use crate::dot::DotBuilder;
use crate::http::Request;

/// Routes grouped by the constraints on the client typology they all have to meet.
#[derive(Debug, Clone)]
pub struct ClientTypologyMatcher<T> {
    any_client_typology: PathAndQueryMatcher<T>,
    constraint_groups: BTreeMap<Vec<RouteClientTypology>, PathAndQueryMatcher<T>>,
    count: usize,
    config: Arc<RouterConfig>,
}

impl<T> ClientTypologyMatcher<T> {
    pub fn new(config: Arc<RouterConfig>) -> Self {
        ClientTypologyMatcher {
            any_client_typology: PathAndQueryMatcher::new(config.clone()),
            constraint_groups: BTreeMap::new(),
            count: 0,
            config,
        }
    }

    pub fn insert(&mut self, route: Arc<Route<T>>) {
        self.count += 1;

        let Some(constraints) = route.client_typology().cloned() else {
            self.any_client_typology.insert(route);

            return;
        };

        self.constraint_groups
            .entry(constraints)
            .or_insert_with(|| PathAndQueryMatcher::new(self.config.clone()))
            .insert(route);
    }

    pub fn remove(&mut self, id: &str) -> Option<Arc<Route<T>>> {
        let mut removed = self.any_client_typology.remove(id);

        if removed.is_none() {
            self.constraint_groups.retain(|_, matcher| {
                if let Some(route) = matcher.remove(id) {
                    removed = Some(route);
                }

                !matcher.is_empty()
            });
        }

        if removed.is_some() {
            self.count -= 1;
        }

        removed
    }

    pub fn batch_remove(&mut self, ids: &HashSet<String>) -> bool {
        self.any_client_typology.batch_remove(ids);

        self.constraint_groups.retain(|_, matcher| {
            matcher.batch_remove(ids);

            !matcher.is_empty()
        });
        self.count = self.any_client_typology.len() + self.constraint_groups.values().map(PathAndQueryMatcher::len).sum::<usize>();

        self.is_empty()
    }

    pub fn match_request(&self, request: &Request) -> Vec<Arc<Route<T>>> {
        let mut routes = self.any_client_typology.match_request(request);
        let scores = scores(request);

        for (constraints, matcher) in &self.constraint_groups {
            if constraints.iter().all(|constraint| constraint.match_scores(scores)) {
                routes.extend(matcher.match_request(request));
            }
        }

        routes
    }

    pub fn trace(&self, request: &Request) -> Vec<Trace<T>> {
        let mut traces = self.any_client_typology.trace(request);
        let scores = scores(request);

        for (constraints, matcher) in &self.constraint_groups {
            let mut matched = true;
            let conditions = constraints
                .iter()
                .map(|constraint| {
                    // As when matching, a constraint is not looked at once one failed.
                    let result = matched.then(|| constraint.match_scores(scores));
                    matched = result.unwrap_or(false);

                    TraceInfoClientTypologyCondition {
                        result,
                        condition: constraint.clone(),
                    }
                })
                .collect();

            traces.push(Trace::new(
                matched,
                true,
                matcher.len() as u64,
                if matched { matcher.trace(request) } else { Vec::new() },
                TraceInfo::ClientTypologyGroup { conditions },
            ));
        }

        traces
    }

    pub fn cache(&mut self, limit: u64, level: u64) -> u64 {
        let mut new_limit = self.any_client_typology.cache(limit, level);

        for matcher in self.constraint_groups.values_mut() {
            new_limit = matcher.cache(new_limit, level);
        }

        new_limit
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// Without the scores of the request, none of its typologies has a score.
fn scores(request: &Request) -> &ClientTypologyScores {
    static NONE: ClientTypologyScores = ClientTypologyScores::new();

    request
        .enrichment
        .as_ref()
        .and_then(|enrichment| enrichment.client_typology.as_ref())
        .map_or(&NONE, |client_typology| &client_typology.scores)
}

#[cfg(feature = "dot")]
impl<V> DotBuilder for ClientTypologyMatcher<V> {
    fn graph(&self, id: &mut u32, graph: &mut Graph) -> Option<String> {
        let node_name = format!("client_typology_matcher_{}", id);
        *id += 1;

        graph.add_node(Node::new(node_name.as_str()).label("client typology matcher"));

        if let Some(key) = self.any_client_typology.graph(id, graph) {
            graph.add_edge(Edge::new(&node_name, &key, "any client typology"));
        }

        for (constraints, matcher) in &self.constraint_groups {
            if let Some(key) = matcher.graph(id, graph) {
                graph.add_edge(Edge::new(
                    &node_name,
                    &key,
                    format!("client typology group {:?}", constraints).as_str(),
                ));
            }
        }

        Some(node_name)
    }
}
