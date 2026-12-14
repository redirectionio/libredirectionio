#[cfg(feature = "router")]
mod captcha;
#[cfg(not(target_arch = "wasm32"))]
mod ffi;
mod log_override;
mod log_tags;
mod peer_override;
mod request_header_filter;
#[cfg(feature = "router")]
mod run;
mod status_code_update;
#[cfg(feature = "router")]
mod trace;
mod unit_trace;

use std::{cell::RefCell, collections::BTreeSet, fmt::Debug, rc::Rc};
#[cfg(feature = "router")]
use std::{iter::FromIterator, sync::Arc};

use linked_hash_set::LinkedHashSet;
#[cfg(feature = "router")]
pub use run::RunExample;
use serde::{Deserialize, Serialize};
pub use status_code_update::StatusCodeUpdate;
#[cfg(feature = "router")]
pub use trace::TraceAction;

#[cfg(feature = "router")]
use crate::action::captcha::Verdict;
pub use crate::action::unit_trace::UnitTrace;
#[cfg(feature = "router")]
use crate::api::{Captcha, CaptchaProvider, Rule};
#[cfg(feature = "router")]
use crate::http::Request;
#[cfg(feature = "router")]
use crate::router::Route;
use crate::{
    action::{
        log_override::LogOverride,
        log_tags::LogTags,
        peer_override::PeerOverride,
        request_header_filter::{RequestHeaderFilterAction, is_protected_request_header},
    },
    api::{BodyFilter, HeaderFilter, Peer, TextAction, TextBodyFilter, VariableValue},
    filter::{FilterBodyAction, FilterHeaderAction},
    http::{Enrichment, Header},
    marker::StaticOrDynamic,
};

/// Version of the agent <-> proxy-module wire protocol this build speaks. The agent
/// advertises it inside the MATCH action (see `Action::agent_protocol_version_*`) so a
/// proxy module can tell whether the agent understands newer commands before sending
/// them. Mirrors `REDIRECTIONIO_PROTOCOL_VERSION_MAJOR`/`_MINOR` in the C modules.
/// `RULE_COUNT` was introduced in 1.1.
pub const PROTOCOL_VERSION_MAJOR: u8 = 1;
pub const PROTOCOL_VERSION_MINOR: u8 = 1;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Action {
    status_code_update: Option<StatusCodeUpdate>,
    header_filters: Vec<HeaderFilterAction>,
    body_filters: Vec<BodyFilterAction>,
    // In 3.0 remove this
    pub rule_ids: LinkedHashSet<String>,
    #[serde(default)]
    rule_traces: Vec<RuleTrace>,
    #[serde(default)]
    pub rules_applied: LinkedHashSet<String>,
    log_override: Option<LogOverride>,
    peer_override: Option<PeerOverride>,
    #[serde(default)]
    log_tags: Vec<LogTags>,
    #[serde(default)]
    request_header_filters: Vec<RequestHeaderFilterAction>,
    #[serde(default)]
    variables: Vec<(String, VariableValue)>,
    // Protocol version the agent speaks, advertised to proxy modules in the MATCH
    // response. Absent (0.0) when the action comes from an agent that predates protocol
    // negotiation, which a module reads as "does not support newer commands".
    #[serde(default)]
    agent_protocol_version_major: u8,
    #[serde(default)]
    agent_protocol_version_minor: u8,
    /// Given back by the agent for the log of the request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enrichment: Option<Enrichment>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleTrace {
    id: String,
    on_response_status_codes: Vec<u16>,
    exclude_response_status_codes: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct HeaderFilterAction {
    filter: HeaderFilter,
    on_response_status_codes: Vec<u16>,
    exclude_response_status_codes: bool,
    rule_id: Option<String>,
    // Only set when the rule has a response header variable: the value is then replaced in `filter_headers`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    variables: Vec<(String, VariableValue)>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct BodyFilterAction {
    filter: BodyFilter,
    on_response_status_codes: Vec<u16>,
    exclude_response_status_codes: bool,
    rule_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    variables: Vec<(String, VariableValue)>,
}

impl Default for Action {
    fn default() -> Action {
        Action {
            status_code_update: None,
            header_filters: Vec::new(),
            body_filters: Vec::new(),
            rule_ids: LinkedHashSet::new(),
            rule_traces: Vec::new(),
            rules_applied: LinkedHashSet::new(),
            log_override: None,
            peer_override: None,
            log_tags: Vec::new(),
            request_header_filters: Vec::new(),
            variables: Vec::new(),
            agent_protocol_version_major: 0,
            agent_protocol_version_minor: 0,
            enrichment: None,
        }
    }
}

impl Action {
    pub fn get_applied_rule_ids(&self) -> &LinkedHashSet<String> {
        &self.rules_applied
    }

    /// Stamp the protocol version the agent speaks so proxy modules can negotiate
    /// capabilities from the MATCH response.
    pub fn set_agent_protocol_version(&mut self, major: u8, minor: u8) {
        self.agent_protocol_version_major = major;
        self.agent_protocol_version_minor = minor;
    }

    pub fn set_enrichment(&mut self, enrichment: Option<Enrichment>) {
        self.enrichment = enrichment;
    }

    pub fn enrichment(&self) -> Option<&Enrichment> {
        self.enrichment.as_ref()
    }

    /// Whether the agent that produced this action understands the `RULE_COUNT` command,
    /// introduced in protocol 1.1. Older agents advertise no version (0.0) -> false.
    pub fn agent_supports_rule_count(&self) -> bool {
        (self.agent_protocol_version_major, self.agent_protocol_version_minor) >= (1, 1)
    }

    pub fn get_applied_rule_ids_vec(&self) -> Vec<String> {
        self.rules_applied.iter().cloned().collect::<Vec<String>>()
    }

    #[cfg(feature = "router")]
    pub fn get_target(route: &Route<Rule>, request: &Request) -> Option<String> {
        let markers_captured = route.capture(request);
        let variables = route.handler().variables(&markers_captured, request);
        let rule = route.handler();

        rule.target.as_ref().map(|t| {
            let mut value = StaticOrDynamic::replace(t.clone(), &variables, true);

            if let Some(skipped_query_params) = request.path_and_query_skipped.skipped_query_params.as_ref() {
                if value.contains('?') {
                    value.push('&');
                } else {
                    value.push('?');
                }

                value.push_str(skipped_query_params.as_str());
            }

            value
        })
    }

    #[cfg(feature = "router")]
    pub fn from_route_rule(route: Arc<Route<Rule>>, request: &Request) -> (Option<Action>, bool, bool, Option<String>) {
        let markers_captured = route.capture(request);
        let variables = route.handler().variables(&markers_captured, request);
        let rule = route.handler();

        if let Some(sampling) = rule.source.sampling {
            let percent_rand = sampling.clamp(0, 100);
            let random_value = (rand::random::<u32>() % 100) + 1;

            match (request.sampling_override, random_value > percent_rand) {
                (Some(false), _) => return (None, false, false, None),
                (None, true) => return (None, false, false, None),
                _ => (),
            }
        }

        let on_response_status_codes = match rule.source.response_status_codes.as_ref() {
            None => Vec::new(),
            Some(codes) => codes.clone(),
        };

        let status_code_update = match rule.status_code.unwrap_or(0) {
            0 => None,
            redirect_code => Some(StatusCodeUpdate {
                status_code: redirect_code,
                on_response_status_codes: on_response_status_codes.clone(),
                exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                fallback_status_code: 0,
                rule_id: Some(rule.id.clone()),
                fallback_rule_id: None,
                unit_id: rule.redirect_unit_id.clone(),
                target_hash: Some("status_code".to_string()),
            }),
        };

        let mut header_filters = Vec::new();
        let mut body_filters = Vec::new();
        let deferred_variables = if variables.iter().any(|(_, value)| value.is_response_header()) {
            variables.clone()
        } else {
            Vec::new()
        };
        let replace_now = |value: &String| {
            if deferred_variables.is_empty() {
                StaticOrDynamic::replace(value.clone(), &variables, true)
            } else {
                value.clone()
            }
        };

        if let Some(target) = &rule.target
            && !target.is_empty()
        {
            let mut value = replace_now(target);

            if let Some(skipped_query_params) = request.path_and_query_skipped.skipped_query_params.as_ref() {
                if value.contains('?') {
                    value.push('&');
                } else {
                    value.push('?');
                }

                value.push_str(skipped_query_params.as_str());
            }

            header_filters.push(HeaderFilterAction {
                filter: HeaderFilter {
                    action: "override".to_string(),
                    value,
                    header: "Location".to_string(),
                    id: rule.redirect_unit_id.clone(),
                    target_hash: rule.target_hash.clone(),
                },
                on_response_status_codes: match rule.source.response_status_codes.as_ref() {
                    None => Vec::new(),
                    Some(on_response) => on_response.clone(),
                },
                exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                rule_id: Some(rule.id.clone()),
                variables: deferred_variables.clone(),
            })
        }

        if let Some(rule_header_filters) = rule.header_filters.as_ref() {
            for filter in rule_header_filters {
                header_filters.push(HeaderFilterAction {
                    filter: HeaderFilter {
                        action: filter.action.clone(),
                        header: filter.header.clone(),
                        value: replace_now(&filter.value),
                        id: filter.id.clone(),
                        target_hash: filter.target_hash.clone(),
                    },
                    on_response_status_codes: on_response_status_codes.clone(),
                    exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                    rule_id: Some(rule.id.clone()),
                    variables: deferred_variables.clone(),
                });
            }
        }

        if let Some(rule_body_filters) = rule.body_filters.as_ref() {
            for filter in rule_body_filters {
                let filter = if deferred_variables.is_empty() {
                    filter.clone_with_variables_replaced(&variables)
                } else {
                    Some(filter.clone())
                };

                let Some(filter) = filter else {
                    continue;
                };

                body_filters.push(BodyFilterAction {
                    filter,
                    on_response_status_codes: on_response_status_codes.clone(),
                    exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                    rule_id: Some(rule.id.clone()),
                    variables: deferred_variables.clone(),
                });
            }
        }

        let mut log_tags = match rule.log_tags.as_ref() {
            Some(tags) if !tags.is_empty() => vec![LogTags {
                tags: if deferred_variables.is_empty() {
                    LogTags::resolve(tags, &variables)
                } else {
                    tags.clone()
                },
                variables: deferred_variables.clone(),
                rule_id: Some(rule.id.clone()),
                on_response_status_codes: on_response_status_codes.clone(),
                exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                unit_id: rule.log_tags_unit_id.clone(),
            }],
            _ => Vec::new(),
        };

        if let Some(captcha) = rule.captcha.as_ref() {
            let now = request.created_at.unwrap_or_else(chrono::Utc::now).timestamp();

            match captcha.provider {
                // A challenge needs to replace the response before the backend produces it.
                _ if !on_response_status_codes.is_empty() => (),
                // A project whose secret is not drawn yet serves no challenge, rather than one signed with nothing.
                _ if captcha.secret.as_deref().unwrap_or_default().is_empty() => (),
                CaptchaProvider::ProofOfWork => match captcha::verify(captcha, request, now) {
                    Verdict::Passed => log_tags.push(Action::captcha_log_tags(rule, captcha, "captcha:passed")),
                    verdict => {
                        // Stops there, so that no other rule answers in place of the challenge.
                        return (
                            Some(Action::captcha_challenge(rule, captcha, request, now, verdict)),
                            rule.reset.unwrap_or(false),
                            true,
                            rule.configuration_reset_unit_id.clone(),
                        );
                    }
                },
                CaptchaProvider::Unknown => tracing::warn!("unsupported captcha provider, you may need to update your agent or module"),
            }
        }

        let action = Action {
            status_code_update,
            header_filters,
            body_filters,
            rule_ids: LinkedHashSet::from_iter(vec![rule.id.clone()]),
            rule_traces: vec![RuleTrace {
                on_response_status_codes: on_response_status_codes.clone(),
                exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                id: rule.id.clone(),
            }],
            rules_applied: LinkedHashSet::new(),
            log_override: rule.log_override.map(|log_override| LogOverride {
                log_override,
                rule_id: Some(rule.id.clone()),
                on_response_status_codes: on_response_status_codes.clone(),
                exclude_response_status_codes: rule.source.exclude_response_status_codes.is_some(),
                fallback_log_override: None,
                fallback_rule_id: None,
                unit_id: rule.configuration_log_unit_id.clone(),
            }),
            peer_override: if let Some(peer) = rule.peer_override.clone()
                && on_response_status_codes.is_empty()
            {
                Some(PeerOverride {
                    peer,
                    rule_id: Some(rule.id.clone()),
                    unit_id: rule.peer_unit_id.clone(),
                })
            } else {
                None
            },
            log_tags,
            // The request is sent before any response exists, so a response status trigger cannot apply,
            // and a response header variable falls back to its default.
            request_header_filters: match rule.request_header_filters.as_ref() {
                Some(filters) if on_response_status_codes.is_empty() => {
                    let request_variables = VariableValue::resolve_response_headers(&variables, &[]);

                    filters
                        .iter()
                        .filter(|filter| !is_protected_request_header(&filter.header))
                        .map(|filter| RequestHeaderFilterAction {
                            filter: HeaderFilter {
                                action: filter.action.clone(),
                                header: filter.header.clone(),
                                value: StaticOrDynamic::replace(filter.value.clone(), &request_variables, true),
                                id: filter.id.clone(),
                                target_hash: filter.target_hash.clone(),
                            },
                            rule_id: Some(rule.id.clone()),
                        })
                        .collect()
                }
                _ => Vec::new(),
            },
            // Older proxy modules fail to deserialize an action holding a variable kind they do not know.
            variables: variables.into_iter().filter(|(_, value)| !value.is_response_header()).collect(),
            agent_protocol_version_major: 0,
            agent_protocol_version_minor: 0,
            enrichment: None,
        };

        (
            Some(action),
            rule.reset.unwrap_or(false),
            rule.stop.unwrap_or(false),
            rule.configuration_reset_unit_id.clone(),
        )
    }

    #[cfg(feature = "router")]
    fn captcha_challenge(rule: &Rule, captcha: &Captcha, request: &Request, now: i64, verdict: Verdict) -> Action {
        let header = |name: &str, value: &str| HeaderFilterAction {
            filter: HeaderFilter {
                action: "override".to_string(),
                header: name.to_string(),
                value: value.to_string(),
                id: captcha.id.clone(),
                target_hash: Some(format!("header::{}", name.to_lowercase())),
            },
            on_response_status_codes: Vec::new(),
            exclude_response_status_codes: false,
            rule_id: Some(rule.id.clone()),
            variables: Vec::new(),
        };

        Action {
            status_code_update: Some(StatusCodeUpdate {
                status_code: 403,
                on_response_status_codes: Vec::new(),
                exclude_response_status_codes: false,
                fallback_status_code: 0,
                rule_id: Some(rule.id.clone()),
                fallback_rule_id: None,
                unit_id: captcha.id.clone(),
                target_hash: Some("status_code".to_string()),
            }),
            header_filters: vec![
                header("Content-Type", "text/html; charset=utf-8"),
                // The challenge is bound to a single client, a cache must never share it.
                header("Cache-Control", "no-store, private"),
            ],
            body_filters: vec![BodyFilterAction {
                filter: BodyFilter::Text(TextBodyFilter {
                    action: TextAction::Replace,
                    content: captcha::challenge_page(captcha, request, now),
                    id: captcha.id.clone(),
                    target_hash: None,
                }),
                on_response_status_codes: Vec::new(),
                exclude_response_status_codes: false,
                rule_id: Some(rule.id.clone()),
                variables: Vec::new(),
            }],
            rule_ids: LinkedHashSet::from_iter(vec![rule.id.clone()]),
            rule_traces: vec![RuleTrace {
                id: rule.id.clone(),
                on_response_status_codes: Vec::new(),
                exclude_response_status_codes: false,
            }],
            log_tags: vec![Action::captcha_log_tags(
                rule,
                captcha,
                if verdict == Verdict::Rejected {
                    "captcha:rejected"
                } else {
                    "captcha:challenged"
                },
            )],
            ..Action::default()
        }
    }

    #[cfg(feature = "router")]
    fn captcha_log_tags(rule: &Rule, captcha: &Captcha, tag: &str) -> LogTags {
        LogTags {
            tags: vec![tag.to_string()],
            rule_id: Some(rule.id.clone()),
            on_response_status_codes: Vec::new(),
            exclude_response_status_codes: false,
            unit_id: captcha.id.clone(),
            variables: Vec::new(),
        }
    }

    #[cfg(feature = "router")]
    pub fn merge(&mut self, other: Self) {
        self.status_code_update = match other.status_code_update {
            None => self.status_code_update.clone(),
            Some(new_status_code_update) => match &self.status_code_update {
                None => Some(new_status_code_update),
                Some(old_status_code_update) => {
                    if !old_status_code_update.on_response_status_codes.is_empty()
                        || new_status_code_update.on_response_status_codes.is_empty()
                    {
                        Some(new_status_code_update)
                    } else {
                        Some(StatusCodeUpdate {
                            status_code: new_status_code_update.status_code,
                            on_response_status_codes: new_status_code_update.on_response_status_codes,
                            exclude_response_status_codes: new_status_code_update.exclude_response_status_codes,
                            fallback_status_code: old_status_code_update.status_code,
                            rule_id: new_status_code_update.rule_id,
                            target_hash: new_status_code_update.target_hash,
                            fallback_rule_id: old_status_code_update.rule_id.clone(),
                            unit_id: new_status_code_update.unit_id,
                        })
                    }
                }
            },
        };

        for filter in other.header_filters {
            self.header_filters.push(filter);
        }

        for filter in other.body_filters {
            self.body_filters.push(filter);
        }

        for rule_id in other.rule_ids {
            self.rule_ids.insert(rule_id);
        }

        for rule_trace in other.rule_traces {
            self.rule_traces.push(rule_trace);
        }

        if let Some(other_log_override) = other.log_override {
            self.log_override = match &self.log_override {
                None => Some(other_log_override),
                Some(self_log_override) => {
                    if !self_log_override.on_response_status_codes.is_empty() || other_log_override.on_response_status_codes.is_empty() {
                        Some(other_log_override)
                    } else {
                        Some(LogOverride {
                            log_override: other_log_override.log_override,
                            rule_id: other_log_override.rule_id,
                            on_response_status_codes: other_log_override.on_response_status_codes,
                            exclude_response_status_codes: other_log_override.exclude_response_status_codes,
                            fallback_log_override: Some(self_log_override.log_override),
                            fallback_rule_id: self_log_override.rule_id.clone(),
                            unit_id: self_log_override.unit_id.clone(),
                        })
                    }
                }
            }
        }

        if let Some(other_peer_override) = other.peer_override {
            self.peer_override = Some(other_peer_override);
        }

        self.log_tags.extend(other.log_tags);
        self.request_header_filters.extend(other.request_header_filters);
        self.variables.extend(other.variables);
    }

    #[cfg(feature = "router")]
    pub fn from_routes_rule(mut routes: Vec<Arc<Route<Rule>>>, request: &Request, unit_trace: Option<Rc<RefCell<UnitTrace>>>) -> Action {
        let mut action = Action::default();
        routes.sort();

        for route in routes {
            let (action_rule_opt, reset, stop, configuration_unit_id) = Action::from_route_rule(route, request);

            if let Some(action_rule) = action_rule_opt {
                if reset {
                    if let (Some(trace), Some(unit_id)) = (&unit_trace, &configuration_unit_id) {
                        trace.borrow_mut().add_unit_id_with_target("configuration::reset", unit_id.as_str());
                    }
                    action = action_rule;
                } else {
                    action.merge(action_rule);
                }

                if stop {
                    if let (Some(trace), Some(unit_id)) = (&unit_trace, &configuration_unit_id) {
                        trace.borrow_mut().add_unit_id_with_target("configuration::stop", unit_id.as_str());
                    }
                    return action;
                }
            }
        }

        action
    }

    pub fn get_final_status_code_with_fallback(
        &mut self,
        response_status_code: u16,
        fallback_status_code: u16,
        unit_trace: Rc<RefCell<UnitTrace>>,
    ) -> (u16, u16) {
        let action_status_code = self.get_status_code(response_status_code, Some(unit_trace.clone()));
        if response_status_code == 0 && action_status_code == 0 {
            let final_status_code = self.get_status_code(fallback_status_code, Some(unit_trace));
            (final_status_code, fallback_status_code)
        } else {
            (action_status_code, response_status_code)
        }
    }

    pub fn get_peer(&mut self, unit_trace: Option<Rc<RefCell<UnitTrace>>>) -> Option<&Peer> {
        match self.peer_override.as_ref() {
            None => None,
            Some(peer_override) => {
                if let Some(rule_id) = peer_override.rule_id.as_ref() {
                    self.rules_applied.insert(rule_id.clone());

                    if let Some(trace) = &unit_trace {
                        trace.borrow_mut().rule_ids_applied.insert(rule_id.to_string());

                        if let Some(unit_id) = &peer_override.unit_id {
                            trace.borrow_mut().add_unit_id_with_target("peer_override", unit_id);
                        }
                    }
                }

                Some(&peer_override.peer)
            }
        }
    }

    pub fn get_status_code(&mut self, response_status_code: u16, unit_trace: Option<Rc<RefCell<UnitTrace>>>) -> u16 {
        match self.status_code_update.as_ref() {
            None => 0,
            Some(status_code_update) => {
                let (status, rule_applied) = status_code_update.get_status_code(response_status_code);

                if let Some(rule_id) = rule_applied {
                    if let Some(trace) = unit_trace {
                        trace.borrow_mut().rule_ids_applied.insert(rule_id.to_string());

                        if let (Some(target_hash), Some(unit_id)) = (&status_code_update.target_hash, &status_code_update.unit_id) {
                            trace.borrow_mut().add_unit_id_with_target(target_hash.as_str(), unit_id.as_str());
                        }
                    }

                    self.rules_applied.insert(rule_id.to_string());
                }

                status
            }
        }
    }

    pub fn filter_headers(
        &mut self,
        headers: Vec<Header>,
        response_status_code: u16,
        add_rule_ids_header: bool,
        unit_trace: Option<Rc<RefCell<UnitTrace>>>,
    ) -> Vec<Header> {
        let mut filters = Vec::new();

        for trace in &self.rule_traces {
            if trace.on_response_status_codes.is_empty() {
                self.rules_applied.insert(trace.id.clone());
                continue;
            }

            if !trace.exclude_response_status_codes && trace.on_response_status_codes.contains(&response_status_code) {
                self.rules_applied.insert(trace.id.clone());
                continue;
            }

            if trace.exclude_response_status_codes && !trace.on_response_status_codes.contains(&response_status_code) {
                self.rules_applied.insert(trace.id.clone());
            }
        }

        for filter in self.header_filters.as_slice() {
            if !filter.on_response_status_codes.is_empty() {
                if !filter.exclude_response_status_codes && !filter.on_response_status_codes.contains(&response_status_code) {
                    continue;
                }

                if filter.exclude_response_status_codes && filter.on_response_status_codes.contains(&response_status_code) {
                    continue;
                }
            }

            let mut header_filter = filter.filter.clone();

            if !filter.variables.is_empty() {
                let variables = VariableValue::resolve_response_headers(&filter.variables, &headers);
                header_filter.value = StaticOrDynamic::replace(header_filter.value, &variables, true);
            }

            filters.push(header_filter);

            if let Some(rule_id) = filter.rule_id.as_ref() {
                self.rules_applied.insert(rule_id.clone());
            }
        }

        for log_tags in &mut self.log_tags {
            log_tags.resolve_response_headers(&headers);
        }

        let mut new_headers = match FilterHeaderAction::new(filters) {
            None => headers,
            Some(filter_action) => filter_action.filter(headers, unit_trace.clone()),
        };

        if let Some(trace) = unit_trace {
            trace.borrow_mut().rule_ids_applied.extend(self.get_applied_rule_ids().clone());
        }

        if add_rule_ids_header {
            new_headers.push(Header {
                name: "X-RedirectionIo-RuleIds".to_string(),
                value: self.get_applied_rule_ids().iter().cloned().collect::<Vec<String>>().join(";"),
            });
        }

        new_headers
    }

    /// Body filters deliberately apply whatever `response_status_code` is - 206 and 304
    /// included, unless the rule's own status-code trigger says otherwise. Several rules can
    /// combine on one request (e.g. one filters the body while another rewrites the status
    /// code to 200), so only the rule author can judge whether the composed response is
    /// coherent; besides, gating on the backend status would let clients bypass
    /// content-replacement rules by sending a `Range` header. Do not add status-based guards
    /// here - the only built-in restriction is content-type based, in
    /// `FilterBodyActionItem::new` (no text splicing into binary content types).
    pub fn create_filter_body(
        &mut self,
        response_status_code: u16,
        headers: &[Header],
        unit_trace: Option<Rc<RefCell<UnitTrace>>>,
    ) -> Option<FilterBodyAction> {
        let mut filters = Vec::new();
        for filter in self.body_filters.as_slice() {
            if !filter.on_response_status_codes.is_empty() {
                if !filter.exclude_response_status_codes && !filter.on_response_status_codes.contains(&response_status_code) {
                    continue;
                }

                if filter.exclude_response_status_codes && filter.on_response_status_codes.contains(&response_status_code) {
                    continue;
                }
            }

            if let Some(rule_id) = filter.rule_id.as_ref() {
                self.rules_applied.insert(rule_id.clone());
            }

            if filter.variables.is_empty() {
                filters.push(filter.filter.clone());
            } else if let Some(body_filter) = filter
                .filter
                .clone_with_variables_replaced(&VariableValue::resolve_response_headers(&filter.variables, headers))
            {
                filters.push(body_filter);
            }
        }

        let body_filter = FilterBodyAction::new(filters, headers, unit_trace, self.variables.clone());

        if body_filter.is_empty() { None } else { Some(body_filter) }
    }

    pub fn should_log_request(
        &mut self,
        allow_log_config: bool,
        response_status_code: u16,
        unit_trace: Option<Rc<RefCell<UnitTrace>>>,
    ) -> bool {
        match self.log_override.as_ref() {
            None => allow_log_config,
            Some(log_override) => {
                let (allow_log, rule_applied_id, handled) = log_override.get_log_override(response_status_code);

                if handled && let (Some(trace), Some(unit_id)) = (unit_trace, &log_override.unit_id) {
                    trace.borrow_mut().add_unit_id_with_target("configuration::log", unit_id);
                }

                if let Some(rule_id) = rule_applied_id {
                    self.rules_applied.insert(rule_id);
                }

                allow_log.unwrap_or(allow_log_config)
            }
        }
    }

    pub fn get_log_tags(&self, response_status_code: u16, unit_trace: Option<Rc<RefCell<UnitTrace>>>) -> Vec<String> {
        let mut tags = BTreeSet::new();

        for log_tags in self.log_tags.iter().filter(|log_tags| log_tags.applies_to(response_status_code)) {
            tags.extend(log_tags.resolved_tags());

            if let (Some(trace), Some(unit_id)) = (&unit_trace, &log_tags.unit_id) {
                trace.borrow_mut().add_unit_id_with_target("log_tags", unit_id);
            }
        }

        tags.into_iter().collect()
    }

    pub fn has_request_header_filters(&self) -> bool {
        !self.request_header_filters.is_empty()
    }

    /// Filters the headers of the request forwarded to the backend. The request headers
    /// used for matching and logging are left untouched.
    pub fn filter_request_headers(&mut self, headers: Vec<Header>, unit_trace: Option<Rc<RefCell<UnitTrace>>>) -> Vec<Header> {
        let mut filters = Vec::new();

        for filter in &self.request_header_filters {
            filters.push(filter.filter.clone());

            if let Some(rule_id) = filter.rule_id.as_ref() {
                self.rules_applied.insert(rule_id.clone());

                if let Some(trace) = &unit_trace {
                    trace.borrow_mut().rule_ids_applied.insert(rule_id.clone());
                }
            }
        }

        match FilterHeaderAction::new(filters) {
            None => headers,
            Some(filter_action) => filter_action.filter(headers, unit_trace),
        }
    }

    pub fn need_proxification(&self) -> bool {
        if let Some(update) = &self.status_code_update
            && !update.on_response_status_codes.is_empty()
        {
            return true;
        }

        if let Some(log_override) = &self.log_override
            && !log_override.on_response_status_codes.is_empty()
        {
            return true;
        }

        if !self.header_filters.is_empty() {
            return true;
        }

        if !self.body_filters.is_empty() {
            return true;
        }

        false
    }
}

#[cfg(test)]
mod agent_protocol_tests {
    use super::Action;

    #[test]
    fn missing_version_fields_default_to_unsupported() {
        // An action JSON produced by an agent that predates protocol negotiation has no
        // version fields; #[serde(default)] makes them 0.0, i.e. rule-count unsupported.
        let json =
            r#"{"status_code_update":null,"header_filters":[],"body_filters":[],"rule_ids":[],"log_override":null,"peer_override":null}"#;
        let action: Action = serde_json::from_str(json).unwrap();

        assert!(!action.agent_supports_rule_count());
    }

    #[test]
    fn version_1_1_supports_rule_count_through_serialization() {
        let mut action = Action::default();
        action.set_agent_protocol_version(1, 1);

        // Round-trip through JSON, as it travels in the MATCH response.
        let serialized = serde_json::to_string(&action).unwrap();
        let parsed: Action = serde_json::from_str(&serialized).unwrap();

        assert!(parsed.agent_supports_rule_count());
    }

    #[test]
    fn version_1_0_does_not_support_rule_count() {
        let mut action = Action::default();
        action.set_agent_protocol_version(1, 0);

        assert!(!action.agent_supports_rule_count());
    }
}
