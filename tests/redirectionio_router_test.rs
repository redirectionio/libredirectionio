#![allow(unknown_lints)]
#![allow(clippy::all)]

extern crate redirectionio;

#[rustfmt::skip]
mod generated_tests {

use redirectionio::router::{Router, Trace};
use redirectionio::RouterConfig;
use redirectionio::api::Rule;
use redirectionio::http::{Request, Header, PathAndQueryWithSkipped};
use redirectionio::action::Action;

fn setup_00_common_rules() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"simple-foobar-rule","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_00_common_rules_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_00_common_rules();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_00_common_rules_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_00_common_rules();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_01_straight_rule_match() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"any-host-path","rank":0,"source":{"path":"/foo"},"status_code":301,"target":"/any-host--path-only"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"any-host-path-query","rank":0,"source":{"path":"/foo","query":"bar=baz"},"status_code":301,"target":"/any-host--path-query"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"any-host-query-only","rank":0,"source":{"path":"/","query":"bar=baz"},"status_code":301,"target":"/any-host--query-only"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"empty","rank":0,"source":{"path":"/"},"status_code":301,"target":"/empty"}"#).expect("cannot deserialize");
    router.insert(route_4);

    let route_5: Rule = serde_json::from_str(r#"{"id":"example-net-host-only","rank":0,"source":{"host":"example.net","path":"/"},"status_code":301,"target":"/example.net--host-only"}"#).expect("cannot deserialize");
    router.insert(route_5);

    let route_6: Rule = serde_json::from_str(r#"{"id":"example-net-host-path","rank":0,"source":{"host":"example.net","path":"/foo"},"status_code":301,"target":"/example.net--host-path-only"}"#).expect("cannot deserialize");
    router.insert(route_6);

    let route_7: Rule = serde_json::from_str(r#"{"id":"example-net-host-path-query","rank":0,"source":{"host":"example.net","path":"/foo","query":"bar=baz"},"status_code":301,"target":"/example.net--host-path-query"}"#).expect("cannot deserialize");
    router.insert(route_7);

    let route_8: Rule = serde_json::from_str(r#"{"id":"host","rank":0,"source":{"host":"example.org","path":"/"},"status_code":301,"target":"/example.org--host-only"}"#).expect("cannot deserialize");
    router.insert(route_8);

    let route_9: Rule = serde_json::from_str(r#"{"id":"host-path-query","rank":0,"source":{"host":"example.org","path":"/foo","query":"bar=baz"},"status_code":301,"target":"/example.org--host-path-query"}"#).expect("cannot deserialize");
    router.insert(route_9);

    let route_10: Rule = serde_json::from_str(r#"{"id":"host-with-path","rank":0,"source":{"host":"example.org","path":"/foo"},"status_code":301,"target":"/example.org--host-path-only"}"#).expect("cannot deserialize");
    router.insert(route_10);

    let route_11: Rule = serde_json::from_str(r#"{"id":"host-with-query","rank":0,"source":{"host":"example.org","path":"/","query":"bar=baz"},"status_code":301,"target":"/example.org--host-query-only"}"#).expect("cannot deserialize");
    router.insert(route_11);

    let route_12: Rule = serde_json::from_str(r#"{"id":"path-with-plus-sign","rank":0,"source":{"host":"www.domain.nl","path":"/zwart+janstraat"},"status_code":301,"target":"/plus-sign"}"#).expect("cannot deserialize");
    router.insert(route_12);

    let route_13: Rule = serde_json::from_str(r#"{"id":"path-with-space-percent-encoded","rank":0,"source":{"host":"example.net","path":"/i%20have%20space"},"status_code":301,"target":"/space"}"#).expect("cannot deserialize");
    router.insert(route_13);

    router.cache(Some(100));
    router
}


#[test]
fn test_01_straight_rule_match_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/example.org--host-path-only"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?bar=baz"#), r#"/foo?bar=baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/example.org--host-path-query"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/?q"#), r#"/?q"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_01_straight_rule_match_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/?"#), r#"/?"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/empty"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"?bar2=baz"#), r#"?bar2=baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_01_straight_rule_match_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?bar=baz"#), r#"/foo?bar=baz"#.to_string(),Some(r#"foobar.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/any-host--path-query"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.net"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/example.net--host-path-only"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?bar=baz"#), r#"/foo?bar=baz"#.to_string(),Some(r#"example.net"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/example.net--host-path-query"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_9() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/i%20have%20space"#), r#"/i%20have%20space"#.to_string(),Some(r#"example.net"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/space"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_10() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/i have space"#), r#"/i have space"#.to_string(),Some(r#"example.net"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/space"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_01_straight_rule_match_11() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_01_straight_rule_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/zwart+janstraat"#), r#"/zwart+janstraat"#.to_string(),Some(r#"www.domain.nl"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/plus-sign"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_03_priority_match() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"complex-example","rank":10,"source":{"path":"/foo"},"status_code":301,"target":"/complex-example-org"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"complex-example-net","rank":10,"source":{"path":"/foo"},"status_code":301,"target":"/complex-example-net"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"straight-any-host","rank":1,"source":{"path":"/foo"},"status_code":301,"target":"/straight-any-host"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"straight-example-net","rank":20,"source":{"host":"example.net","path":"/foo"},"status_code":301,"target":"/straight-example-net"}"#).expect("cannot deserialize");
    router.insert(route_4);

    let route_5: Rule = serde_json::from_str(r#"{"id":"straigth-example","rank":1,"source":{"host":"example.org","path":"/foo"},"status_code":301,"target":"/straight-example-org"}"#).expect("cannot deserialize");
    router.insert(route_5);

    let route_6: Rule = serde_json::from_str(r#"{"id":"straigth-example-same-rank-but-after","rank":1,"source":{"host":"example.fr","path":"/foo"},"status_code":301,"target":"/straight-example-fr"}"#).expect("cannot deserialize");
    router.insert(route_6);

    router.cache(Some(100));
    router
}


#[test]
fn test_03_priority_match_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_03_priority_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/straight-example-org"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_03_priority_match_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_03_priority_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.com"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/straight-any-host"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_03_priority_match_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_03_priority_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.net"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/straight-example-net"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_03_priority_match_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_03_priority_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.fr"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/straight-example-fr"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_04_rfc3986_relative_references() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"doublepathSource","rank":0,"source":{"path":"//xyz"},"status_code":301,"target":"/xyz"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"doublepathSourceWithHost","rank":0,"source":{"host":"yolo.com","path":"//doubledragon"},"status_code":301,"target":"/simpledragon"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"doublepathTarget","rank":0,"source":{"path":"/source"},"status_code":301,"target":"//target"}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_04_rfc3986_relative_references_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_04_rfc3986_relative_references();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"//xyz"#), r#"//xyz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/xyz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_04_rfc3986_relative_references_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_04_rfc3986_relative_references();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/xyz"#), r#"/xyz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_04_rfc3986_relative_references_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_04_rfc3986_relative_references();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"//target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_04_rfc3986_relative_references_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_04_rfc3986_relative_references();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"//doubledragon"#), r#"//doubledragon"#.to_string(),Some(r#"yolo.com"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/simpledragon"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_05_query_parameters_order() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-inverted-with-query-parameters","rank":0,"source":{"path":"/foo","query":"c=c&b=b"},"status_code":302,"target":"/bar-inverted"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-with-query-parameters","rank":0,"source":{"path":"/foo","query":"a=a&b=b"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_05_query_parameters_order_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_05_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?a=a&b=b"#), r#"/foo?a=a&b=b"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_05_query_parameters_order_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_05_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?b=b&a=a"#), r#"/foo?b=b&a=a"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_05_query_parameters_order_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_05_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?a=a&b=b&c=c"#), r#"/foo?a=a&b=b&c=c"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_05_query_parameters_order_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_05_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?b=b&c=c"#), r#"/foo?b=b&c=c"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-inverted"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_05_query_parameters_order_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_05_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?c=c&b=b"#), r#"/foo?c=c&b=b"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-inverted"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_06_emojis() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"simple-emoji-rule","rank":0,"source":{"path":"/🍕"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_06_emojis_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_06_emojis();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/🍕"#), r#"/🍕"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_07_internationalized_domain_name() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"ascii-form-host-with-path","rank":0,"source":{"host":"example.xn--fiqs8s","path":"/foo2"},"status_code":301,"target":"/bar2"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"idn-form--host-with-path","rank":0,"source":{"host":"example.xn--fiqs8s","path":"/foo"},"status_code":301,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_07_internationalized_domain_name_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_07_internationalized_domain_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.xn--fiqs8s"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_07_internationalized_domain_name_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_07_internationalized_domain_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),Some(r#"example.xn--fiqs8s"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar2"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_custom_body() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_text","content":"{\"pets\":[{\"name\":\"Jo\",\"species\":\"Parrot\",\"birthYear\":2016},{\"name\":\"Charlotte\",\"species\":\"Cat\",\"birthYear\":2008}]}"}],"header_filters":[{"action":"override","header":"Content-Type","value":"application/json"}],"id":"action-custom-body","rank":0,"source":{"path":"/json-body"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_text","content":"{\"pets\":[{\"name\":\"Jo\",\"species\":\"Parrot\",\"birthYear\":2016},{\"name\":\"Charlotte\",\"species\":\"Cat\",\"birthYear\":2008}]}"}],"header_filters":[{"action":"override","header":"Content-Type","value":"text/javascript"}],"id":"action-custom-body-with-header","rank":0,"source":{"path":"/json-body-and-header"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_custom_body_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_custom_body();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/json-body"#), r#"/json-body"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[Header { name: r#"Content-Type"#.to_string(), value: r#"text/plain"#.to_string() }, ], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#""#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"{"pets":[{"name":"Jo","species":"Parrot","birthYear":2016},{"name":"Charlotte","species":"Cat","birthYear":2008}]}"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"Content-Type"#.to_string(),
        value: r#"text/plain"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"Content-Type"#).iter().find(|x| x.as_str() == r#"application/json"#);

    assert!(value.is_some());

}

#[test]
fn test_action_custom_body_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_custom_body();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/json-body-and-header"#), r#"/json-body-and-header"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[Header { name: r#"Content-Type"#.to_string(), value: r#"text/plain"#.to_string() }, ], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#""#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"{"pets":[{"name":"Jo","species":"Parrot","birthYear":2016},{"name":"Charlotte","species":"Cat","birthYear":2008}]}"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"Content-Type"#.to_string(),
        value: r#"text/plain"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"Content-Type"#).iter().find(|x| x.as_str() == r#"text/javascript"#);

    assert!(value.is_some());

}

fn setup_action_disable_log() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"action-disable-log","log_override":false,"rank":0,"reset":true,"source":{"path":"/no-log"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"action-enabled-log","log_override":true,"rank":0,"reset":true,"source":{"path":"/with-log"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_disable_log_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_disable_log();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/no-log"#), r#"/no-log"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), false);
}

#[test]
fn test_action_disable_log_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_disable_log();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/no-log-2"#), r#"/no-log-2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_action_disable_log_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_disable_log();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/with-log"#), r#"/with-log"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_filter_header_add() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Foo","value":"foo2"}],"id":"action-header-add","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_filter_header_add_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_add();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Foo"#.to_string(),
        value: r#"foo1"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo1"#);

    assert!(value.is_some());

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

}

#[test]
fn test_action_filter_header_add_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_add();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

}

fn setup_action_filter_header_default() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"default","header":"X-Foo","value":"foo2"}],"id":"action-header-default","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_filter_header_default_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_default();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Foo"#.to_string(),
        value: r#"foo1"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo1"#);

    assert!(value.is_some());

}

#[test]
fn test_action_filter_header_default_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_default();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

}

fn setup_action_filter_header_override() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"override","header":"X-Foo","value":"foo2"}],"id":"action-header-override","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_filter_header_override_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_override();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Foo"#.to_string(),
        value: r#"foo1"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Bar"#);

    assert!(value.is_none());

}

#[test]
fn test_action_filter_header_override_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_override();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Bar"#);

    assert!(value.is_none());

}

fn setup_action_filter_header_remove() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"remove","header":"X-Foo","value":""}],"id":"action-header-remove","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_filter_header_remove_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_remove();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Foo"#.to_string(),
        value: r#"foo1"#.to_string(),
    });

    response_headers.push(Header {
        name: r#"X-Bar"#.to_string(),
        value: r#"bar"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Bar"#).iter().find(|x| x.as_str() == r#"bar"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Foo"#);

    assert!(value.is_none());

}

fn setup_action_filter_header_replace() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"replace","header":"X-Foo","value":"foo2"}],"id":"action-header-replace","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_filter_header_replace_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Foo"#.to_string(),
        value: r#"foo1"#.to_string(),
    });

    response_headers.push(Header {
        name: r#"X-Bar"#.to_string(),
        value: r#"bar"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo2"#);

    assert!(value.is_some());

    let value = header_map.get_all(r#"X-Bar"#).iter().find(|x| x.as_str() == r#"bar"#);

    assert!(value.is_some());

}

#[test]
fn test_action_filter_header_replace_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_filter_header_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Bar"#.to_string(),
        value: r#"bar"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Bar"#).iter().find(|x| x.as_str() == r#"bar"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Foo"#);

    assert!(value.is_none());

}

fn setup_action_html_after() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"after_html","css_selector":"html > body > h1","value":"<h2>After</h2>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_after_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_after();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Title</h1><h2>After</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_after_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_after();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_after_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_after();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1><h2>Exists</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Title</h1><h2>After</h2><h2>Exists</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_append() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_html","css_selector":"html > body","value":"<h1>Append</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_append_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_append();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Append</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_append_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_append();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exist</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Exist</h1><h1>Append</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_append_ignore() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_html","css_selector":"html > body","ignore_css_selector":"html > body > h1","value":"<h1>Append</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_append_ignore_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_append_ignore();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Append</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_append_ignore_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_append_ignore();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exist</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Exist</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_before() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"before_html","css_selector":"html > body > h2","value":"<h1>Before</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_before_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_before();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h2>Sub title</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Before</h1><h2>Sub title</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_before_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_before();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_before_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_before();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exists</h1><h2>Sub title</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Exists</h1><h1>Before</h1><h2>Sub title</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_legacy_body_end() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"","element_tree":["html","body"],"value":"<h1>Append</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_legacy_body_end_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_body_end();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Append</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_legacy_body_end_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_body_end();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exist</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Exist</h1><h1>Append</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_legacy_body_start() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"prepend_child","css_selector":"","element_tree":["html","body"],"value":"<h1>Prepend</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_legacy_body_start_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_body_start();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Prepend</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_legacy_body_start_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_body_start();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exist</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Prepend</h1><h1>Exist</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_legacy_head_end() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"","element_tree":["html","head"],"value":"<title>Append</title>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_legacy_head_end_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_head_end();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Append</title></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_legacy_head_end_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_head_end();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta>Exist</meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta>Exist</meta><title>Append</title></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_legacy_head_start() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"prepend_child","css_selector":"","element_tree":["html","head"],"value":"<title>Prepend</title>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_legacy_head_start_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_head_start();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Prepend</title></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_legacy_head_start_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_legacy_head_start();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta>Exist</meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Prepend</title><meta>Exist</meta></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_prepend() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"prepend_html","css_selector":"html > body","value":"<h1>Prepend</h1>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_prepend_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_prepend();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Prepend</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_prepend_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_prepend();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Exist</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>Prepend</h1><h1>Exist</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_remove() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"remove_html","css_selector":"html > body > h1"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_remove_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_remove();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_remove_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_remove();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_replace() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_html","css_selector":"html > body > h1","value":"<h2>Replaced</h2>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_replace_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>Replaced</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_replace_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>Replaced</h2><h2>Replaced</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_replace_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_replace_first() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_html","css_selector":"html > body > h1:first-child","value":"<h2>Replaced</h2>"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_replace_first_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace_first();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>Replaced</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_replace_first_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace_first();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>Replaced</h2><h1>Title</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_replace_first_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_replace_first();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_html_to_markdown() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"html_to_markdown"}],"id":"html-rule","rank":0,"source":{"path":"/"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_html_to_markdown_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"# Title
"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_to_markdown_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#""#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_to_markdown_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>Title</h1><h2>Exists</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"# Title

## Exists
"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_to_markdown_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Page title</title></head><body><h1>Title</h1><h2>Exists</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"---
title: Page title
---

# Title

## Exists
"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_to_markdown_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(b"\xc2\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc3\x84\xc2\x89\x00\x00\x00\x0a\x49\x44\x41\x54\x78\xc3\x9a\x63\xc3\xb8\x0f\x04\x00\x09\xc3\xb9\x02\xc3\xb5\xc2\xa7\xc3\xa2\xc3\x88\xc2\xb0\x00\x00\x00\x00\x49\x45\x4e\x44\xc2\xae\x42\x60\xc2\x82".to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&new_body, b"\xc2\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc3\x84\xc2\x89\x00\x00\x00\x0a\x49\x44\x41\x54\x78\xc3\x9a\x63\xc3\xb8\x0f\x04\x00\x09\xc3\xb9\x02\xc3\xb5\xc2\xa7\xc3\xa2\xc3\x88\xc2\xb0\x00\x00\x00\x00\x49\x45\x4e\x44\xc2\xae\x42\x60\xc2\x82");

    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_html_to_markdown_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_html_to_markdown();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(b"\xc2\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc3\x84\xc2\x89\x00\x00\x00\x0a\x49\x44\x41\x54\x78\xc3\x9a\x63\xc3\xb8\x0f\x04\x00\x09\xc3\xb9\x02\xc3\xb5\xc2\xa7\xc3\xa2\xc3\x88\xc2\xb0\x00\x00\x00\x00\x49\x45\x4e\x44\xc2\xae\x42\x60\xc2\x82".to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&new_body, b"\xc2\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc3\x84\xc2\x89\x00\x00\x00\x0a\x49\x44\x41\x54\x78\xc3\x9a\x63\xc3\xb8\x0f\x04\x00\x09\xc3\xb9\x02\xc3\xb5\xc2\xa7\xc3\xa2\xc3\x88\xc2\xb0\x00\x00\x00\x00\x49\x45\x4e\x44\xc2\xae\x42\x60\xc2\x82");

    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_log_tags() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"action-log-tags","log_tags":["campaign","seo"],"rank":0,"source":{"path":"/tags"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"action-log-tags-after-stop","log_tags":["second"],"rank":1,"source":{"path":"/tags-stop"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"action-log-tags-before-reset","log_tags":["before"],"rank":2,"source":{"path":"/tags-reset"}}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"action-log-tags-merged","log_tags":["seo","blog"],"rank":2,"source":{"path":"/tags"}}"#).expect("cannot deserialize");
    router.insert(route_4);

    let route_5: Rule = serde_json::from_str(r#"{"id":"action-log-tags-on-status","log_tags":["not-found"],"rank":0,"source":{"path":"/tags","response_status_codes":[404]}}"#).expect("cannot deserialize");
    router.insert(route_5);

    let route_6: Rule = serde_json::from_str(r#"{"id":"action-log-tags-reset","log_tags":["after"],"rank":1,"reset":true,"source":{"path":"/tags-reset"}}"#).expect("cannot deserialize");
    router.insert(route_6);

    let route_7: Rule = serde_json::from_str(r#"{"id":"action-log-tags-stop","log_tags":["first"],"rank":2,"source":{"path":"/tags-stop"},"stop":true}"#).expect("cannot deserialize");
    router.insert(route_7);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_log_tags_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_log_tags();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/tags"#), r#"/tags"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"blog"#.to_string(), r#"campaign"#.to_string(), r#"seo"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_action_log_tags_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_log_tags();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/tags"#), r#"/tags"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 404;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"blog"#.to_string(), r#"campaign"#.to_string(), r#"not-found"#.to_string(), r#"seo"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_action_log_tags_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_log_tags();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/tags-reset"#), r#"/tags-reset"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"after"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_action_log_tags_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_log_tags();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/tags-stop"#), r#"/tags-stop"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"first"#.to_string(), ] as Vec<String>);
}


fn setup_action_request_header() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"action-request-header","rank":2,"request_header_filters":[{"action":"override","header":"X-Backend-Override","value":"override"},{"action":"add","header":"X-Backend-Add","value":"added"},{"action":"default","header":"X-Backend-Default","value":"default"},{"action":"remove","header":"Cookie","value":""}],"source":{"path":"/request-header"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"action-request-header-before-reset","rank":2,"request_header_filters":[{"action":"override","header":"X-Before","value":"before"}],"source":{"path":"/request-header-reset"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"action-request-header-on-status","rank":0,"request_header_filters":[{"action":"override","header":"X-Not-Found","value":"yes"}],"source":{"path":"/request-header-on-status","response_status_codes":[404]}}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"action-request-header-protected","rank":0,"request_header_filters":[{"action":"override","header":"Host","value":"evil.example.com"},{"action":"remove","header":"Content-Length","value":""},{"action":"override","header":"X-Allowed","value":"yes"}],"source":{"path":"/request-header-protected"}}"#).expect("cannot deserialize");
    router.insert(route_4);

    let route_5: Rule = serde_json::from_str(r#"{"id":"action-request-header-reset","rank":1,"request_header_filters":[{"action":"override","header":"X-After","value":"after"}],"reset":true,"source":{"path":"/request-header-reset"}}"#).expect("cannot deserialize");
    router.insert(route_5);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_request_header_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_request_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/request-header"#), r#"/request-header"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Backend-Override"#.to_string(), r#"client"#.to_string(), false);
    request.add_header(r#"X-Backend-Add"#.to_string(), r#"client"#.to_string(), false);
    request.add_header(r#"X-Backend-Default"#.to_string(), r#"client"#.to_string(), false);
    request.add_header(r#"Cookie"#.to_string(), r#"session=1"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-Backend-Override"#.to_string(), r#"override"#.to_string()), (r#"X-Backend-Add"#.to_string(), r#"client"#.to_string()), (r#"X-Backend-Default"#.to_string(), r#"client"#.to_string()), (r#"X-Backend-Add"#.to_string(), r#"added"#.to_string()), ] as Vec<(String, String)>);
}

#[test]
fn test_action_request_header_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_request_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/request-header"#), r#"/request-header"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-Backend-Override"#.to_string(), r#"override"#.to_string()), (r#"X-Backend-Add"#.to_string(), r#"added"#.to_string()), (r#"X-Backend-Default"#.to_string(), r#"default"#.to_string()), ] as Vec<(String, String)>);
}

#[test]
fn test_action_request_header_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_request_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/request-header-protected"#), r#"/request-header-protected"#.to_string(),None,None,None,None,None);
    request.add_header(r#"Host"#.to_string(), r#"example.com"#.to_string(), false);
    request.add_header(r#"Content-Length"#.to_string(), r#"0"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"Host"#.to_string(), r#"example.com"#.to_string()), (r#"Content-Length"#.to_string(), r#"0"#.to_string()), (r#"X-Allowed"#.to_string(), r#"yes"#.to_string()), ] as Vec<(String, String)>);
}

#[test]
fn test_action_request_header_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_request_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/request-header-on-status"#), r#"/request-header-on-status"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 404;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![] as Vec<(String, String)>);
}

#[test]
fn test_action_request_header_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_request_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/request-header-reset"#), r#"/request-header-reset"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-After"#.to_string(), r#"after"#.to_string()), ] as Vec<(String, String)>);
}

fn setup_action_reset() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Bar","value":"bar"}],"id":"action-after","rank":0,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Foo","value":"foo"}],"id":"action-before","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"action-stop","rank":1,"reset":true,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_reset_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_reset();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Bar"#).iter().find(|x| x.as_str() == r#"bar"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Foo"#);

    assert!(value.is_none());

}

fn setup_action_robots_txt() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_text","content":"User-Agent: *"}],"id":"action-serve-robotxt","rank":0,"source":{"path":"/robots.txt"},"status_code":200}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_robots_txt_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_robots_txt();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/robots.txt"#), r#"/robots.txt"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 200);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#""#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"User-Agent: *"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_canonical() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"link[rel=\"canonical\"]","element_tree":["html","head"],"value":"<link rel=\"canonical\" href=\"http://example.com/new-url\" />"},{"action":"replace","css_selector":"link[rel=\"canonical\"]","element_tree":["html","head","link"],"value":"<link rel=\"canonical\" href=\"http://example.com/new-url\" />"}],"id":"override-title-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_canonical_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical" href="yolo" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical" /><link rel="canonical" href="yolo" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical" href="yolo" /><link rel="canonical" href="yolo 2" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_canonical_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_canonical();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="canonical" href="yolo"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="canonical" href="http://example.com/new-url" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_content_security_policy() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[http-equiv=\"Content-Security-Policy\" i]","element_tree":["html","head"],"value":"<meta http-equiv=\"Content-Security-Policy\" content=\"default-src &#039;self&#039; https://cdn.example.com\" />"},{"action":"replace","css_selector":"meta[http-equiv=\"Content-Security-Policy\" i]","element_tree":["html","head","meta"],"value":"<meta http-equiv=\"Content-Security-Policy\" content=\"default-src &#039;self&#039; https://cdn.example.com\" />"}],"id":"override-content-security-policy-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_content_security_policy_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_content_security_policy();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta charset="utf-8"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src &#039;self&#039; https://cdn.example.com" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_content_security_policy_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_content_security_policy();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta http-equiv="Content-Security-Policy" content="default-src 'self'"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta http-equiv="Content-Security-Policy" content="default-src &#039;self&#039; https://cdn.example.com" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_content_security_policy_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_content_security_policy();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta http-equiv="X-UA-Compatible" content="IE=edge"><meta http-equiv="content-security-policy" content="default-src 'self'" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta http-equiv="X-UA-Compatible" content="IE=edge"><meta http-equiv="Content-Security-Policy" content="default-src &#039;self&#039; https://cdn.example.com" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_meta_author() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[name=\"author\"]","element_tree":["html","head"],"value":"<meta name=\"author\" content=\"Author name\" />"},{"action":"replace","css_selector":"meta[name=\"author\"]","element_tree":["html","head","meta"],"value":"<meta name=\"author\" content=\"Author name\" />"}],"id":"override-meta-author-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_meta_author_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author" content="Old Author name" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author" /><meta name="author" content="Old Author name" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author" content="Old first Author name" /><meta name="author" content="Old second Author name" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_author_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_author();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="author" content="Old Author name"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="author" content="Author name" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_meta_description() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[name=\"description\"]","element_tree":["html","head"],"value":"<meta name=\"description\" content=\"New Description\" />"},{"action":"replace","css_selector":"meta[name=\"description\"]","element_tree":["html","head","meta"],"value":"<meta name=\"description\" content=\"New Description\" />"}],"id":"override-meta-description-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_meta_description_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_description_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="description" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_description_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="description" content="Old Description" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_description_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_description_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="description"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_description_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="description" content="Old Description"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_meta_keywords() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[name=\"keywords\"]","element_tree":["html","head"],"value":"<meta name=\"keywords\" content=\"some, keywords, here\" />"},{"action":"replace","css_selector":"meta[name=\"keywords\"]","element_tree":["html","head","meta"],"value":"<meta name=\"keywords\" content=\"some, keywords, here\" />"}],"id":"override-meta-keywords-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_meta_keywords_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="keywords" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="keywords" content="these, were, old, keywords" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="keywords"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta name="keywords" content="these, were, old, keywords"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_meta_keywords_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_meta_keywords();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><link rel="shortcut icon" href="/favicon.ico"></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><link rel="shortcut icon" href="/favicon.ico"><meta name="keywords" content="some, keywords, here" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_description() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:description\"]","element_tree":["html","head"],"value":"<meta property=\"og:description\" content=\"🍕🍕 Pizza rapido 🍕🍕\" />"},{"action":"replace","css_selector":"meta[property=\"og:description\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:description\" content=\"🍕🍕 Pizza rapido 🍕🍕\" />"}],"id":"override-og-description-emoji-rule","rank":0,"source":{"host":"","path":"/pizza-rapido","query":""}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:description\"]","element_tree":["html","head"],"value":"<meta property=\"og:description\" content=\"New Description\" />"},{"action":"replace","css_selector":"meta[property=\"og:description\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:description\" content=\"New Description\" />"}],"id":"override-og-description-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_description_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><description>Old description</description><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><description>Old description</description><meta /><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><description>Old description</description><meta /><meta property="og:description" content="Old Description" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><description>Old description</description><meta /><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><description>Old description</description><meta><meta property="og:description" content="Old Description" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><description>Old description</description><meta><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><description>Old description</description><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><description>Old description</description><meta><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><description>Old description</description><meta property="no-closing"><meta property="og:description" content="Old Description" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><description>Old description</description><meta property="no-closing"><meta property="og:description" content="New Description" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_description_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_description();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/pizza-rapido"#), r#"/pizza-rapido"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta property="og:description" content="Pizza rapido" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta property="og:description" content="🍕🍕 Pizza rapido 🍕🍕" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_image() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:image\"]","element_tree":["html","head"],"value":"<meta property=\"og:image\" content=\"/some-image.png\" />"},{"action":"replace","css_selector":"meta[property=\"og:image\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:image\" content=\"/some-image.png\" />"}],"id":"override-og-image-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_image_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_image();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:image" content="/some-image.png" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_image_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_image();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta property="og:image" content="/some-image.png" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_image_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_image();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /><meta property="og:image" content="/old-image.png" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:image" content="/some-image.png" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_image_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_image();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta property="no-closing"><meta property="og:image" content="/old-image.png" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta property="no-closing"><meta property="og:image" content="/some-image.png" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_locale() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:locale\"]","element_tree":["html","head"],"value":"<meta property=\"og:locale\" content=\"fr_FR\" />"},{"action":"replace","css_selector":"meta[property=\"og:locale\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:locale\" content=\"fr_FR\" />"}],"id":"override-og-locale-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_locale_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_locale();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:locale" content="fr_FR" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_locale_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_locale();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta property="og:locale" content="fr_FR" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_locale_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_locale();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /><meta property="og:locale" content="en_GB" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:locale" content="fr_FR" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_locale_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_locale();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta property="no-closing"><meta property="og:locale" content="en_GB" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta property="no-closing"><meta property="og:locale" content="fr_FR" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_site_name() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:site_name\"]","element_tree":["html","head"],"value":"<meta property=\"og:site_name\" content=\"redirection.io\" />"},{"action":"replace","css_selector":"meta[property=\"og:site_name\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:site_name\" content=\"redirection.io\" />"}],"id":"override-og-site_name-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_site_name_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_site_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:site_name" content="redirection.io" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_site_name_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_site_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><meta property="og:site_name" content="redirection.io" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_site_name_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_site_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /><meta property="og:site_name" content="JoliCode" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:site_name" content="redirection.io" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_site_name_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_site_name();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta property="no-closing"><meta property="og:site_name" content="JoliCode" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta property="no-closing"><meta property="og:site_name" content="redirection.io" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_title() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:title\"]","element_tree":["html","head"],"value":"<meta property=\"og:title\" content=\"New Title\" />"},{"action":"replace","css_selector":"meta[property=\"og:title\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:title\" content=\"New Title\" />"}],"id":"override-og-title-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_title_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Old title</title><meta /><meta property="og:title" content="New Title" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_title_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:title" content="New Title" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_title_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta /><meta property="og:title" content="Old Title" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Old title</title><meta /><meta property="og:title" content="New Title" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_title_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta property="no-closing"><meta property="og:title" content="Old Title" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>Old title</title><meta property="no-closing"><meta property="og:title" content="New Title" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_type() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:type\"]","element_tree":["html","head"],"value":"<meta property=\"og:type\" content=\"website\" />"},{"action":"replace","css_selector":"meta[property=\"og:type\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:type\" content=\"website\" />"}],"id":"override-og-type-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_type_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_type();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:type" content="website" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_type_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_type();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:type" content="website" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_type_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_type();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /><meta property="og:type" content="article" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:type" content="website" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_type_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_type();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta property="no-closing"><meta property="og:type" content="article" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta property="no-closing"><meta property="og:type" content="website" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_og_url() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"meta[property=\"og:url\"]","element_tree":["html","head"],"value":"<meta property=\"og:url\" content=\"https://redirection.io/features\" />"},{"action":"replace","css_selector":"meta[property=\"og:url\"]","element_tree":["html","head","meta"],"value":"<meta property=\"og:url\" content=\"https://redirection.io/features\" />"}],"id":"override-og-url-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_og_url_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_url();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><url>Old url</url><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><url>Old url</url><meta /><meta property="og:url" content="https://redirection.io/features" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_url_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_url();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><meta property="og:url" content="https://redirection.io/features" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_url_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_url();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><url>Old url</url><meta /><meta property="og:url" content="https://jolicode.com/" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><url>Old url</url><meta /><meta property="og:url" content="https://redirection.io/features" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_og_url_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_og_url();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><url>Old url</url><meta property="no-closing"><meta property="og:url" content="https://jolicode.com/" /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><url>Old url</url><meta property="no-closing"><meta property="og:url" content="https://redirection.io/features" /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_seo_override_title() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_child","css_selector":"title","element_tree":["html","head"],"value":"<title>New Title</title>"},{"action":"replace","css_selector":"","element_tree":["html","head","title"],"value":"<title>New Title</title>"}],"id":"override-title-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_seo_override_title_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>New Title</title><meta /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_title_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta /><title>New Title</title></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_title_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>New Title</title><meta></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_seo_override_title_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_seo_override_title();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><meta></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><meta><title>New Title</title></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_sitemap() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_text","content":"<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><sitemap><loc>https://redirection.io/sitemap_static.xml</loc></sitemap><sitemap><loc>https://redirection.io/features/sitemap/</loc></sitemap><sitemap><loc>https://redirection.io/news/sitemap/</loc></sitemap></sitemapindex>"}],"id":"action-sitemap","rank":0,"source":{"path":"/sitemap.xml"},"status_code":200}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_sitemap_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_sitemap();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/sitemap.xml"#), r#"/sitemap.xml"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 200);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#""#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><sitemap><loc>https://redirection.io/sitemap_static.xml</loc></sitemap><sitemap><loc>https://redirection.io/features/sitemap/</loc></sitemap><sitemap><loc>https://redirection.io/news/sitemap/</loc></sitemap></sitemapindex>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_stop() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Bar","value":"bar"}],"id":"action-after","rank":0,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Foo","value":"foo"}],"id":"action-before","rank":2,"source":{"path":"/foo"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"action-stop","rank":1,"source":{"path":"/foo"},"stop":true}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_stop_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_stop();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Foo"#).iter().find(|x| x.as_str() == r#"foo"#);

    assert!(value.is_some());

    let value = header_map.get(r#"X-Bar"#);

    assert!(value.is_none());

}

fn setup_action_switch_backend() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"action-switch-backend","peer_override":{"address":"api.example.com:443","allow_invalid_certificates":false,"request_host":"~","sni_host":"api.example.com","tls":true},"rank":0,"source":{"path":"/api"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"action-switch-backend-minimal","peer_override":{"address":"internal.example.com:80","allow_invalid_certificates":false,"request_host":"~","sni_host":"~","tls":false},"rank":0,"source":{"path":"/internal"}}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_switch_backend_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_switch_backend();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/internal"#), r#"/internal"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_switch_backend_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_switch_backend();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/api"#), r#"/api"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_text_append() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_text","content":"new content"}],"id":"override-title-rule","rank":0,"source":{"host":"","path":"/source","query":""}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_text_append_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_text_append();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"Old content"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"Old contentnew content"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_text_prepend() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"prepend_text","content":"new content"}],"id":"override-title-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_text_prepend_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_text_prepend();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"Old content"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"new contentOld content"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_action_text_replace() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace_text","content":"new content"}],"id":"override-title-rule","rank":0,"source":{"path":"/source"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_action_text_replace_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_text_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"Old content"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"new content"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_action_text_replace_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_action_text_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#""#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"new content"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_ignore_all_query_parameters() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":true,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_ignore_all_query_parameters_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_all_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_all_query_parameters_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_all_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1"#), r#"/foo?param1=value1"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param1=value1"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_all_query_parameters_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_all_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param2=value2"#), r#"/foo?param1=value1&param2=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param1=value1&param2=value2"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_all_query_parameters_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_all_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param2=value1&param1=value2"#), r#"/foo?param2=value1&param1=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param2=value1&param1=value2"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_ignore_header_case() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":true,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"header-contains-with-variable","rank":0,"source":{"headers":[{"name":"X-Token","type":"contains","value":"Token"}],"path":"/contains"},"status_code":302,"target":"/token/@token","variables":[{"name":"token","type":{"request_header":{"default":null,"name":"X-Token"}}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"header-equals","rank":0,"source":{"headers":[{"name":"X-Bot","type":"is_equals","value":"GoogleBot"}],"path":"/equals"},"status_code":302,"target":"/bot"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_ignore_header_case_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_header_case();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/equals"#), r#"/equals"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Bot"#.to_string(), r#"googlebot"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bot"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_header_case_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_header_case();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/equals"#), r#"/equals"#.to_string(),None,None,None,None,None);
    request.add_header(r#"x-bot"#.to_string(), r#"GOOGLEBOT"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bot"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_header_case_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_header_case();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/equals"#), r#"/equals"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Bot"#.to_string(), r#"Bingbot"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_ignore_header_case_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_header_case();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/contains"#), r#"/contains"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Token"#.to_string(), r#"myTOKENAbC"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/token/myTOKENAbC"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_ignore_path_case() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":true,"ignore_query_param_order":true,"marketing_query_params":["test"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","rank":0,"source":{"path":"/FOo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-marker","markers":[{"name":"marker","regex":"([A-Z]+?)"}],"rank":0,"source":{"path":"/marker/@marker"},"status_code":302,"target":"/marker-target"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_ignore_path_case_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/Foo"#), r#"/Foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/FOO"#), r#"/FOO"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/FOo"#), r#"/FOo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/marker/test"#), r#"/marker/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/marker-target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/marker/TEST"#), r#"/marker/TEST"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/marker-target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_ignore_path_case_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_ignore_path_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marker() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"foobar-rule","markers":[{"name":"marker","regex":"(?:.+?)"}],"rank":0,"source":{"path":"/foo/@marker"},"status_code":302,"target":"/bar/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-segfault-on-target","markers":[{"name":"marker","regex":"(?:([\\p{Ll}\\p{Lu}\\p{Lt}0-9]|%[0-9A-Z]{2})+?)"}],"rank":0,"source":{"path":"/monthly-tides/North%20Carolina-North%20Shore/@marker"},"status_code":301,"target":"https://www.usharbors.com/harbor/western-pacific-coast/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"transformerRule","markers":[{"name":"marker","regex":"(?:.+?)","transformers":[{"options":null,"type":"dasherize"},{"options":null,"type":"uppercase"}]}],"rank":0,"source":{"path":"/a/@marker"},"status_code":302,"target":"/a/@marker"}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo/test"#), r#"/foo/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar/test"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/a/test"#), r#"/a/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/a/TEST"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/a/test_test"#), r#"/a/test_test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/a/TEST-TEST"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/monthly-tides/North%20Carolina-North%20Shore/test"#), r#"/monthly-tides/North%20Carolina-North%20Shore/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"https://www.usharbors.com/harbor/western-pacific-coast/test"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_case() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":true,"ignore_query_param_order":true,"marketing_query_params":[],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"anything-rule","markers":[{"name":"anything","regex":".*"}],"rank":0,"source":{"path":"/ExampleTest/@anything"},"status_code":301,"target":"/target/@anything"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_case_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/ExampleTest/UPPERCASE"#), r#"/ExampleTest/UPPERCASE"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/UPPERCASE"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_case_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_case();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/ExampleTest/UpErCase"#), r#"/ExampleTest/UpErCase"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/UpErCase"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_in_body_filter() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace","css_selector":"","element_tree":["html","head","title"],"value":"<title>@marker</title>"}],"id":"marker-in-header-filter","markers":[{"name":"marker","regex":"(?:.+?)"}],"rank":0,"source":{"path":"/@marker"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_in_body_filter_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_body_filter();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><head><title>Old title</title><meta /></head></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><head><title>source</title><meta /></head></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_in_header_filter() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"replace","header":"X-Test","value":"@marker"}],"id":"marker-in-body-filter","markers":[{"name":"marker","regex":"(?:.+?)"}],"rank":0,"source":{"path":"/@marker"}}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_in_header_filter_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_header_filter();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Test"#.to_string(),
        value: r#"foo"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Test"#).iter().find(|x| x.as_str() == r#"source"#);

    assert!(value.is_some());

}

fn setup_marker_in_host() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"marker-in-host-rule","markers":[{"name":"marker","regex":"(?:.+?)"}],"rank":0,"source":{"host":"@marker.test.com","path":"/"},"status_code":302,"target":"https://@marker.test.io"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_in_host_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_in_host_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),Some(r#"test.com"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_in_host_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/"#), r#"/"#.to_string(),Some(r#"www.test.com"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"https://www.test.io"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_in_host_multiple_case_and_idn() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"marker-mutliple-case-in-host-rule","markers":[{"name":"marker","regex":"JOHN\\-SNOW([\\p{Ll}]|\\-)+?"},{"name":"Marker","regex":"(com|net|org)"}],"rank":0,"source":{"host":"@marker.test.@Marker","path":"/yolo"},"status_code":302,"target":"https://@Marker.test.@marker.io/hello"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"marker-mutliple-case-in-host-rule-with-idn","markers":[{"name":"marker","regex":"JOHN\\-SNOW([\\p{Ll}]|\\-)+?"},{"name":"Marker","regex":"(com|net|org)"}],"rank":0,"source":{"host":"@marker.xn--tes-x68da.@Marker","path":"/yolo-中国"},"status_code":302,"target":"https://@Marker.test.中.@marker.io/国"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_in_host_multiple_case_and_idn_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host_multiple_case_and_idn();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/yolo"#), r#"/yolo"#.to_string(),Some(r#"JOHN-SNOW-a.test.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"https://org.test.JOHN-SNOW-a.io/hello"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_in_host_multiple_case_and_idn_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host_multiple_case_and_idn();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/yolo-中国"#), r#"/yolo-中国"#.to_string(),Some(r#"com.xn--tes-x68da.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_in_host_multiple_case_and_idn_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host_multiple_case_and_idn();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/yolo-中国"#), r#"/yolo-中国"#.to_string(),Some(r#"JOHN-SNOW-a.xn--tes-x68da.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"https://org.test.中.JOHN-SNOW-a.io/国"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_in_host_multiple_case_and_idn_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_host_multiple_case_and_idn();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/yolo-中国"#), r#"/yolo-中国"#.to_string(),Some(r#"JOHN-SNOW-b.xn--tes-x68da.net"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"https://net.test.中.JOHN-SNOW-b.io/国"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_in_querystring() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"matchany-rule","markers":[{"name":"marker","regex":"(?:.+?)"}],"rank":0,"source":{"path":"/a@marker"},"status_code":302,"target":"/b@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"querystring-rule","markers":[{"name":"marker","regex":"([\\p{Ll}])+?"}],"rank":0,"source":{"path":"/querystring/from","query":"slug=@marker"},"status_code":302,"target":"/querystring/target/some-target/@marker.html"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_in_querystring_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/querystring/from?slug=coucou"#), r#"/querystring/from?slug=coucou"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/querystring/target/some-target/coucou.html"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_in_querystring_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/querystring/from?slug=2048"#), r#"/querystring/from?slug=2048"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_in_querystring_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/querystring/from"#), r#"/querystring/from"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_in_querystring_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_in_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/a?yolo=yala"#), r#"/a?yolo=yala"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/b?yolo=yala"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_camelize() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?","transformers":[{"options":null,"type":"camelize"}]}],"rank":0,"source":{"path":"/camelize/from/@marker"},"status_code":302,"target":"/camelize/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_camelize_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_camelize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_camelize_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_camelize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/Hello-poney"#), r#"/camelize/from/Hello-poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_camelize_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_camelize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/HelloPoney"#), r#"/camelize/from/HelloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_camelize_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_camelize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/hello-pOney"#), r#"/camelize/from/hello-pOney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPOney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_dasherize() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"dasherize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?","transformers":[{"options":null,"type":"dasherize"}]}],"rank":0,"source":{"path":"/dasherize/from/@marker"},"status_code":302,"target":"/dasherize/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_dasherize_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_dasherize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/dasherize/from/HelloPoney"#), r#"/dasherize/from/HelloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/dasherize/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_dasherize_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_dasherize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/dasherize/from/helloPoney"#), r#"/dasherize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/dasherize/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_dasherize_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_dasherize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/dasherize/from/Hello-Poney"#), r#"/dasherize/from/Hello-Poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/dasherize/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_lowercase() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"lowercase-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?","transformers":[{"options":null,"type":"lowercase"}]}],"rank":0,"source":{"path":"/lowercase/from/@marker"},"status_code":302,"target":"/lowercase/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_lowercase_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_lowercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/lowercase/from/HELLO-PONEY"#), r#"/lowercase/from/HELLO-PONEY"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/lowercase/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_lowercase_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_lowercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/lowercase/from/HeLlO-PoNeY"#), r#"/lowercase/from/HeLlO-PoNeY"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/lowercase/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_lowercase_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_lowercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/lowercase/from/hello-poney"#), r#"/lowercase/from/hello-poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/lowercase/target/hello-poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_replace() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"replace-rule","markers":[{"name":"marker","regex":"(cat|dog|fish)","transformers":[{"options":{"something":"cat","with":"tiger"},"type":"replace"}]}],"rank":0,"source":{"path":"/replace/from/@marker"},"status_code":302,"target":"/replace/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"replace-rule-2","markers":[{"name":"marker","regex":".*","transformers":[{"options":{"something":"disappear","with":""},"type":"replace"}]}],"rank":0,"source":{"path":"/replace-2/from/@marker"},"status_code":302,"target":"/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_replace_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/replace/from/poney"#), r#"/replace/from/poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_transformation_replace_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/replace/from/cat"#), r#"/replace/from/cat"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/replace/target/tiger"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_replace_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/replace/from/dog"#), r#"/replace/from/dog"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/replace/target/dog"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_replace_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/replace-2/from/disappear"#), r#"/replace-2/from/disappear"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_replace_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_replace();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/replace-2/from/something"#), r#"/replace-2/from/something"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/something"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_slice() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"slice-middle-rule","markers":[{"name":"marker","regex":"([\\p{Lu}\\p{Lt}])+?","transformers":[{"options":{"from":"5","to":"15"},"type":"slice"}]}],"rank":0,"source":{"path":"/slice-middle/from/@marker"},"status_code":302,"target":"/slice-middle/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"slice-rule","markers":[{"name":"marker","regex":"([\\p{Lu}\\p{Lt}])+?","transformers":[{"options":{"from":"0","to":"10"},"type":"slice"}]}],"rank":0,"source":{"path":"/slice/from/@marker"},"status_code":302,"target":"/slice/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"slice-rule-4-6","markers":[{"name":"marker","regex":".*","transformers":[{"options":{"from":"4","to":"6"},"type":"slice"}]}],"rank":0,"source":{"path":"/slice-rule-4-6/from/@marker"},"status_code":302,"target":"/@marker"}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_slice_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice/from/ABCDEFGHIJKLMNOPQRSTUVWXYZ"#), r#"/slice/from/ABCDEFGHIJKLMNOPQRSTUVWXYZ"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/slice/target/ABCDEFGHIJ"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice/from/ABCD"#), r#"/slice/from/ABCD"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/slice/target/ABCD"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-middle/from/ABCDEFGHIJKLMNOPQRSTUVWXYZ"#), r#"/slice-middle/from/ABCDEFGHIJKLMNOPQRSTUVWXYZ"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/slice-middle/target/FGHIJKLMNO"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-middle/from/ABCDEFGHIJ"#), r#"/slice-middle/from/ABCDEFGHIJ"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/slice-middle/target/FGHIJ"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-middle/from/ABCD"#), r#"/slice-middle/from/ABCD"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/slice-middle/target/"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-rule-4-6/from/anything"#), r#"/slice-rule-4-6/from/anything"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/hi"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-rule-4-6/from/hello"#), r#"/slice-rule-4-6/from/hello"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/o"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_slice_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_slice();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/slice-rule-4-6/from/hey"#), r#"/slice-rule-4-6/from/hey"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_underscorize() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"underscorize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-|_)+?","transformers":[{"options":null,"type":"underscorize"}]}],"rank":0,"source":{"path":"/underscorize/from/@marker"},"status_code":302,"target":"/underscorize/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_underscorize_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_underscorize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/underscorize/from/hello_poney"#), r#"/underscorize/from/hello_poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/underscorize/target/hello_poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_underscorize_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_underscorize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/underscorize/from/hello-poney"#), r#"/underscorize/from/hello-poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/underscorize/target/hello_poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_underscorize_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_underscorize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/underscorize/from/HelloPoney"#), r#"/underscorize/from/HelloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/underscorize/target/hello_poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_underscorize_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_underscorize();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/underscorize/from/helloPoney"#), r#"/underscorize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/underscorize/target/hello_poney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_transformation_uppercase() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"uppercase-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?","transformers":[{"options":null,"type":"uppercase"}]}],"rank":0,"source":{"path":"/uppercase/from/@marker"},"status_code":302,"target":"/uppercase/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_transformation_uppercase_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_uppercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uppercase/from/HELLO-PONEY"#), r#"/uppercase/from/HELLO-PONEY"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/uppercase/target/HELLO-PONEY"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_uppercase_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_uppercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uppercase/from/HeLlO-PoNeY"#), r#"/uppercase/from/HeLlO-PoNeY"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/uppercase/target/HELLO-PONEY"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_transformation_uppercase_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_transformation_uppercase();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uppercase/from/hello-poney"#), r#"/uppercase/from/hello-poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/uppercase/target/HELLO-PONEY"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_type_anything() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"anything-rule","markers":[{"name":"marker","regex":".*"}],"rank":0,"source":{"path":"/anything/from/@marker"},"status_code":302,"target":"/anything/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_anything_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_anything();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/anything/from/f6883ff9-f163-43d7-8177-bfa24277fd20"#), r#"/anything/from/f6883ff9-f163-43d7-8177-bfa24277fd20"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/anything/target/f6883ff9-f163-43d7-8177-bfa24277fd20"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_anything_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_anything();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/anything/from/HELLO"#), r#"/anything/from/HELLO"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/anything/target/HELLO"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_anything_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_anything();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/anything/from/🤘"#), r#"/anything/from/🤘"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/anything/target/%F0%9F%A4%98"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_type_date() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"date-rule","markers":[{"name":"marker","regex":"([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])"}],"rank":0,"source":{"path":"/date/from/@marker"},"status_code":302,"target":"/date/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_date_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_date();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/date/from/2018-11-23"#), r#"/date/from/2018-11-23"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/date/target/2018-11-23"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_date_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_date();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/date/from/2018-23-11"#), r#"/date/from/2018-23-11"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_date_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_date();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/date/from/some-13-01"#), r#"/date/from/some-13-01"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marker_type_datetime() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"datetime-rule","markers":[{"name":"marker","regex":"([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\\.[0-9]+)?(([Zz])|([\\+|\\-]([01][0-9]|2[0-3])(:?[03]0)?))"}],"rank":0,"source":{"path":"/datetime/from/@marker"},"status_code":302,"target":"/datetime/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"datetime-rule-with-transform","markers":[{"name":"marker","regex":"([0-9]+)-(0[1-9]|1[012])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):([0-5][0-9]):([0-5][0-9]|60)(\\.[0-9]+)?(([Zz])|([\\+|\\-]([01][0-9]|2[0-3])(:?[03]0)?))","transformers":[{"options":{"from":"0","to":"10"},"type":"slice"}]}],"rank":0,"source":{"path":"/datetime-transform/from/@marker"},"status_code":302,"target":"/datetime-transform/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_datetime_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_datetime();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/datetime/from/2018-07-15T14:59:12Z"#), r#"/datetime/from/2018-07-15T14:59:12Z"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/datetime/target/2018-07-15T14:59:12Z"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_datetime_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_datetime();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/datetime/from/2018-07-15T14:59:12+02:00"#), r#"/datetime/from/2018-07-15T14:59:12+02:00"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/datetime/target/2018-07-15T14:59:12+02:00"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_datetime_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_datetime();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/datetime/from/2018-07-15 14:59:12Z"#), r#"/datetime/from/2018-07-15 14:59:12Z"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_datetime_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_datetime();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/datetime-transform/from/2018-07-15T14:59:12Z"#), r#"/datetime-transform/from/2018-07-15T14:59:12Z"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/datetime-transform/target/2018-07-15"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_marker_type_enum() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"enum-rule","markers":[{"name":"marker","regex":"(cat|dog|fish)"}],"rank":0,"source":{"path":"/enum/from/@marker"},"status_code":302,"target":"/enum/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_enum_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_enum();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/enum/from/cat"#), r#"/enum/from/cat"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/enum/target/cat"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_enum_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_enum();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/enum/from/cats-eyes"#), r#"/enum/from/cats-eyes"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_enum_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_enum();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/enum/from/dog"#), r#"/enum/from/dog"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/enum/target/dog"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_enum_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_enum();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/enum/from/dogville"#), r#"/enum/from/dogville"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marker_type_integer() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"integer-max-rule","markers":[{"name":"marker","regex":"([0-9]|[1-3][0-9]|4[0-2])"}],"rank":0,"source":{"path":"/integer-max/from/@marker"},"status_code":302,"target":"/integer-max/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"integer-min-max-rule","markers":[{"name":"marker","regex":"(4[2-9]|[5-9][0-9]|[1-9][0-9]{2}|1[0-2][0-9]{2}|13[0-2][0-9]|133[0-7])"}],"rank":0,"source":{"path":"/integer-min-max/from/@marker"},"status_code":302,"target":"/integer-min-max/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"integer-min-rule","markers":[{"name":"marker","regex":"(42|4[3-9]|[5-9][0-9]{1}|[1-9][0-9]{2,})"}],"rank":0,"source":{"path":"/integer-min/from/@marker"},"status_code":302,"target":"/integer-min/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"integer-rule","markers":[{"name":"marker","regex":"[0-9]+"}],"rank":0,"source":{"path":"/integer/from/@marker"},"status_code":302,"target":"/integer/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_4);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_integer_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer/from/2778"#), r#"/integer/from/2778"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/integer/target/2778"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_integer_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer/from/42l33t"#), r#"/integer/from/42l33t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_integer_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer/from/42-l33t"#), r#"/integer/from/42-l33t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_integer_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min/from/112"#), r#"/integer-min/from/112"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/integer-min/target/112"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_integer_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min/from/400"#), r#"/integer-min/from/400"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/integer-min/target/400"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_integer_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min/from/11"#), r#"/integer-min/from/11"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_integer_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-max/from/11"#), r#"/integer-max/from/11"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/integer-max/target/11"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_integer_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-max/from/112"#), r#"/integer-max/from/112"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_integer_9() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min-max/from/806"#), r#"/integer-min-max/from/806"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/integer-min-max/target/806"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_integer_10() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min-max/from/33"#), r#"/integer-min-max/from/33"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_integer_11() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_integer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/integer-min-max/from/2048"#), r#"/integer-min-max/from/2048"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marker_type_string() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"string-allowLowercaseAlphabet-specificCharacters-starting-containing-rule","markers":[{"name":"marker","regex":"JOHN\\-SNOW(([\\p{Ll}]|\\-)*?L33T([\\p{Ll}]|\\-)*?)+?"}],"rank":0,"source":{"path":"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/@marker"},"status_code":302,"target":"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"string-allowPercentEncodedChars-rule","markers":[{"name":"marker","regex":"(%[0-9A-Z]{2})+?"}],"rank":0,"source":{"path":"/string-allowPercentEncodedChars/from/@marker"},"status_code":302,"target":"/string-allowPercentEncodedChars/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"string-containing-rule","markers":[{"name":"marker","regex":"(L33T)+?"}],"rank":0,"source":{"path":"/string-containing/from/@marker"},"status_code":302,"target":"/string-containing/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"string-ending-rule","markers":[{"name":"marker","regex":"([\\p{Ll}]|\\-)+?JOHN\\-SNOW"}],"rank":0,"source":{"path":"/string-ending/from/@marker"},"status_code":302,"target":"/string-ending/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_4);

    let route_5: Rule = serde_json::from_str(r#"{"id":"string-lowercase-digits-allowPercentEncodedChars-rule","markers":[{"name":"marker","regex":"([\\p{Ll}0-9]|%[0-9A-Z]{2})+?"}],"rank":0,"source":{"path":"/string-lowercase-digits-allowPercentEncodedChars/from/@marker"},"status_code":302,"target":"/string-lowercase-digits-allowPercentEncodedChars/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_5);

    let route_6: Rule = serde_json::from_str(r#"{"id":"string-lowercase-rule","markers":[{"name":"marker","regex":"([\\p{Ll}])+?"}],"rank":0,"source":{"path":"/string-lowercase/from/@marker"},"status_code":302,"target":"/string-lowercase/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_6);

    let route_7: Rule = serde_json::from_str(r#"{"id":"string-lowercase-specificCharacters-emoji-rule","markers":[{"name":"marker","regex":"([\\p{Ll}]|\\-|🤘)+?"}],"rank":0,"source":{"path":"/string-lowercase-specificCharacters-emoji/from/@marker"},"status_code":302,"target":"/string-lowercase-specificCharacters-emoji/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_7);

    let route_8: Rule = serde_json::from_str(r#"{"id":"string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}0-9]|\\-|\\.|\\(|\\)|%[0-9A-Z]{2})+?"}],"rank":0,"source":{"path":"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/from/@marker"},"status_code":302,"target":"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_8);

    let route_9: Rule = serde_json::from_str(r#"{"id":"string-lowercase-uppercase-digits-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}0-9])+?"}],"rank":0,"source":{"path":"/string-lowercase-uppercase-digits/from/@marker"},"status_code":302,"target":"/string-lowercase-uppercase-digits/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_9);

    let route_10: Rule = serde_json::from_str(r#"{"id":"string-rule","markers":[{"name":"marker","regex":""}],"rank":0,"source":{"path":"/string/from/@marker"},"status_code":302,"target":"/string/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_10);

    let route_11: Rule = serde_json::from_str(r#"{"id":"string-specificCharacters-other-rule","markers":[{"name":"marker","regex":"(a|\\-|z)+?"}],"rank":0,"source":{"path":"/string-specificCharacters-other/from/@marker"},"status_code":302,"target":"/string-specificCharacters-other/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_11);

    let route_12: Rule = serde_json::from_str(r#"{"id":"string-specificCharacters-rule","markers":[{"name":"marker","regex":"(\\.|\\-|\\+|_|/|=)+?"}],"rank":0,"source":{"path":"/string-specificCharacters/from/@marker"},"status_code":302,"target":"/string-specificCharacters/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_12);

    let route_13: Rule = serde_json::from_str(r#"{"id":"string-starting-rule","markers":[{"name":"marker","regex":"JOHN\\-SNOW([\\p{Ll}]|\\-)+?"}],"rank":0,"source":{"path":"/string-starting/from/@marker"},"status_code":302,"target":"/string-starting/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_13);

    let route_14: Rule = serde_json::from_str(r#"{"id":"string-starting-shit-rule","markers":[{"name":"marker","regex":"\\(\\[A\\-Z\\]\\)\\+([\\p{Ll}]|\\-)+?"}],"rank":0,"source":{"path":"/string-starting-shit/from/@marker"},"status_code":302,"target":"/string-starting-shit/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_14);

    let route_15: Rule = serde_json::from_str(r#"{"id":"string-uppercase-rule","markers":[{"name":"marker","regex":"([\\p{Lu}\\p{Lt}])+?"}],"rank":0,"source":{"path":"/string-uppercase/from/@marker"},"status_code":302,"target":"/string-uppercase/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_15);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_string_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string/from/coucou"#), r#"/string/from/coucou"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase/from/coucou"#), r#"/string-lowercase/from/coucou"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase/target/coucou"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase/from/COUCOU"#), r#"/string-lowercase/from/COUCOU"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase/from/some-string"#), r#"/string-lowercase/from/some-string"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase/from/l33t"#), r#"/string-lowercase/from/l33t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-uppercase/from/COUCOU"#), r#"/string-uppercase/from/COUCOU"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-uppercase/target/COUCOU"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-uppercase/from/coucou"#), r#"/string-uppercase/from/coucou"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-uppercase/from/SOME-STRING"#), r#"/string-uppercase/from/SOME-STRING"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_9() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-uppercase/from/L33T"#), r#"/string-uppercase/from/L33T"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_10() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits/from/coucou"#), r#"/string-lowercase-uppercase-digits/from/coucou"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits/target/coucou"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_11() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits/from/COUCOU"#), r#"/string-lowercase-uppercase-digits/from/COUCOU"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits/target/COUCOU"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_12() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits/from/SOME-STRING"#), r#"/string-lowercase-uppercase-digits/from/SOME-STRING"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_13() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits/from/l33t"#), r#"/string-lowercase-uppercase-digits/from/l33t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits/target/l33t"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_14() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits/from/L33T"#), r#"/string-lowercase-uppercase-digits/from/L33T"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits/target/L33T"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_15() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-specificCharacters/from/-"#), r#"/string-specificCharacters/from/-"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-specificCharacters/target/-"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_16() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-specificCharacters/from/-_.+_-/._-_."#), r#"/string-specificCharacters/from/-_.+_-/._-_."#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-specificCharacters/target/-_.+_-/._-_."#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_17() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-specificCharacters-other/from/z-a-z-a-zz"#), r#"/string-specificCharacters-other/from/z-a-z-a-zz"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-specificCharacters-other/target/z-a-z-a-zz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_18() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-specificCharacters-other/from/azerty"#), r#"/string-specificCharacters-other/from/azerty"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_19() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-specificCharacters-emoji/from/you-rock-dude-🤘"#), r#"/string-lowercase-specificCharacters-emoji/from/you-rock-dude-🤘"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-specificCharacters-emoji/target/you-rock-dude-%F0%9F%A4%98"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_20() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-starting/from/JOHN-SNOW-knows-nothing"#), r#"/string-starting/from/JOHN-SNOW-knows-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-starting/target/JOHN-SNOW-knows-nothing"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_21() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-starting/from/you-know-nothing-JOHN-SNOW"#), r#"/string-starting/from/you-know-nothing-JOHN-SNOW"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_22() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-starting-shit/from/COUCOU-you-know-nothing"#), r#"/string-starting-shit/from/COUCOU-you-know-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_23() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-starting-shit/from/([A-Z])+-knows-nothing"#), r#"/string-starting-shit/from/([A-Z])+-knows-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-starting-shit/target/([A-Z])+-knows-nothing"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_24() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-ending/from/JOHN-SNOW-knows-nothing"#), r#"/string-ending/from/JOHN-SNOW-knows-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_25() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-ending/from/you-know-nothing-JOHN-SNOW"#), r#"/string-ending/from/you-know-nothing-JOHN-SNOW"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-ending/target/you-know-nothing-JOHN-SNOW"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_26() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-ending/from/you-know-nothing-JOHN-SNOWR"#), r#"/string-ending/from/you-know-nothing-JOHN-SNOWR"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_27() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/%2B%3A%26"#), r#"/string-allowPercentEncodedChars/from/%2B%3A%26"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowPercentEncodedChars/target/%2B%3A%26"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_28() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/%3A"#), r#"/string-allowPercentEncodedChars/from/%3A"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowPercentEncodedChars/target/%3A"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_29() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/%2B"#), r#"/string-allowPercentEncodedChars/from/%2B"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowPercentEncodedChars/target/%2B"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_30() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/%26"#), r#"/string-allowPercentEncodedChars/from/%26"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowPercentEncodedChars/target/%26"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_31() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/0%2B0%3Dtoto"#), r#"/string-allowPercentEncodedChars/from/0%2B0%3Dtoto"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_32() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowPercentEncodedChars/from/+:&"#), r#"/string-allowPercentEncodedChars/from/+:&"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_33() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-digits-allowPercentEncodedChars/from/0%2B0%3Dtoto"#), r#"/string-lowercase-digits-allowPercentEncodedChars/from/0%2B0%3Dtoto"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-digits-allowPercentEncodedChars/target/0%2B0%3Dtoto"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_34() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-digits-allowPercentEncodedChars/from/0+0=toto"#), r#"/string-lowercase-digits-allowPercentEncodedChars/from/0+0=toto"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_35() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/from/Medios-de-Comunicaci%C3%B3n-y-Creatividad"#), r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/from/Medios-de-Comunicaci%C3%B3n-y-Creatividad"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/target/Medios-de-Comunicaci%C3%B3n-y-Creatividad"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_36() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/from/Medios-de-Comunicación-y-Creatividad"#), r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/from/Medios-de-Comunicación-y-Creatividad"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-lowercase-uppercase-digits-allowPercentEncodedChars-specificCharacters/target/Medios-de-Comunicaci%C3%B3n-y-Creatividad"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_37() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-containing/from/L33T"#), r#"/string-containing/from/L33T"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-containing/target/L33T"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_38() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-containing/from/L33TL33T"#), r#"/string-containing/from/L33TL33T"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-containing/target/L33TL33T"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_39() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-containing/from/42-L33T-42"#), r#"/string-containing/from/42-L33T-42"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_40() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-L33T-knows-nothing"#), r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-L33T-knows-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/target/JOHN-SNOW-L33T-knows-nothing"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_41() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOWL33T"#), r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOWL33T"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/target/JOHN-SNOWL33T"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_string_42() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/L33T-JOHN-SNOW-knows-nothing"#), r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/L33T-JOHN-SNOW-knows-nothing"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_43() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-l33t"#), r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-l33t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_string_44() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_string();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-L3a3t"#), r#"/string-allowLowercaseAlphabet-specificCharacters-starting-containing/from/JOHN-SNOW-L3a3t"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marker_type_uuid() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"uuid-rule","markers":[{"name":"marker","regex":"[a-fA-F0-9]{8}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{12}"}],"rank":0,"source":{"path":"/uuid/from/@marker"},"status_code":302,"target":"/uuid/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marker_type_uuid_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_uuid();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uuid/from/f6883ff9-f163-43d7-8177-bfa24277fd20"#), r#"/uuid/from/f6883ff9-f163-43d7-8177-bfa24277fd20"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/uuid/target/f6883ff9-f163-43d7-8177-bfa24277fd20"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marker_type_uuid_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_uuid();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uuid/from/HELLO"#), r#"/uuid/from/HELLO"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marker_type_uuid_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marker_type_uuid();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/uuid/from/f688-3ff9-f16343d78177bfa2-4277-fd20"#), r#"/uuid/from/f688-3ff9-f16343d78177bfa2-4277-fd20"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marketing_parameters() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["param1","param2"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marketing_parameters_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1"#), r#"/foo?param1=value1"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param1=value1"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param2=value2"#), r#"/foo?param1=value1&param2=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param1=value1&param2=value2"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param2=value1&param1=value2"#), r#"/foo?param2=value1&param1=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar?param1=value2&param2=value1"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param3=value3"#), r#"/foo?param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marketing_parameters_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param3=value3"#), r#"/foo?param1=value1&param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marketing_parameters_notarget() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["param1","param2"],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marketing_parameters_notarget_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_notarget_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1"#), r#"/foo?param1=value1"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_notarget_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param2=value2"#), r#"/foo?param1=value1&param2=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_notarget_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param2=value1&param1=value2"#), r#"/foo?param2=value1&param1=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_notarget_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param3=value3"#), r#"/foo?param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_marketing_parameters_notarget_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_notarget();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param3=value3"#), r#"/foo?param1=value1&param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_marketing_parameters_with_catch_all() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_campaing","utm_content","utm_medium","utm_source","utm_term"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","markers":[{"name":"params","regex":"(\\?.*)?$"}],"rank":0,"source":{"path":"/us/en/story/276298-christmas-2020/@params"},"status_code":301,"target":"/us/en/story/275996-women-gifts/@params"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_marketing_parameters_with_catch_all_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_with_catch_all();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/us/en/story/276298-christmas-2020/"#), r#"/us/en/story/276298-christmas-2020/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/us/en/story/275996-women-gifts/"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_with_catch_all_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_with_catch_all();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/us/en/story/276298-christmas-2020/?utm_test=123"#), r#"/us/en/story/276298-christmas-2020/?utm_test=123"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/us/en/story/275996-women-gifts/?utm_test=123"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_with_catch_all_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_with_catch_all();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/us/en/story/276298-christmas-2020/?utm_randomstring=123"#), r#"/us/en/story/276298-christmas-2020/?utm_randomstring=123"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/us/en/story/275996-women-gifts/?utm_randomstring=123"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_marketing_parameters_with_catch_all_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_marketing_parameters_with_catch_all();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/us/en/story/276298-christmas-2020/?utm_source=123"#), r#"/us/en/story/276298-christmas-2020/?utm_source=123"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/us/en/story/275996-women-gifts/?utm_source=123"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_no_marketing_parameterst() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["param1","param2"],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_no_marketing_parameterst_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_no_marketing_parameterst_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1"#), r#"/foo?param1=value1"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_no_marketing_parameterst_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param2=value2"#), r#"/foo?param1=value1&param2=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_no_marketing_parameterst_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param2=value1&param1=value2"#), r#"/foo?param2=value1&param1=value2"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_no_marketing_parameterst_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param3=value3"#), r#"/foo?param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_no_marketing_parameterst_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_no_marketing_parameterst();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?param1=value1&param3=value3"#), r#"/foo?param1=value1&param3=value3"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_query_parameters_order() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":false,"marketing_query_params":["param1","param2"],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-inverted-with-query-parameters","rank":0,"source":{"path":"/foo","query":"c=c&b=b"},"status_code":302,"target":"/bar-inverted"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-no-query-parameters","rank":0,"source":{"path":"/no-query","query":""},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"rule-with-query-parameters","rank":0,"source":{"path":"/foo","query":"a=a&b=b"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_query_parameters_order_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?a=a&b=b"#), r#"/foo?a=a&b=b"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_query_parameters_order_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?b=b&a=a"#), r#"/foo?b=b&a=a"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_query_parameters_order_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?a=a&b=b&c=c"#), r#"/foo?a=a&b=b&c=c"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_query_parameters_order_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?b=b&c=c"#), r#"/foo?b=b&c=c"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_query_parameters_order_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?c=c&b=b"#), r#"/foo?c=c&b=b"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-inverted"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_query_parameters_order_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo?a=a&b=b&param1=value1"#), r#"/foo?a=a&b=b&param1=value1"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_query_parameters_order_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_query_parameters_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/no-query"#), r#"/no-query"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_any_host_match() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":true,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":[],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-with-host","rank":20,"source":{"host":"example.com","path":"/foo"},"status_code":302,"target":"/bar-example"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-without-host","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar-no-example"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_any_host_match_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_any_host_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-no-example"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_any_host_match_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_any_host_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.com"#.to_string()),None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-no-example"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_any_host_no_match() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":false,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":[],"pass_marketing_query_params_to_target":false}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-with-host","rank":20,"source":{"host":"example.com","path":"/foo"},"status_code":302,"target":"/bar-example"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-without-host","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar-no-example"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_any_host_no_match_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_any_host_no_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-no-example"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_any_host_no_match_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_any_host_no_match();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.com"#.to_string()),None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar-example"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_client_typology_trigger() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-client-typology-trigger-greater-than","rank":0,"source":{"client_typology":[{"greater_than":{"score":153,"typology":"ai_crawler"}}],"path":"/crawler"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-client-typology-trigger-less-than","rank":0,"source":{"client_typology":[{"lower_than":{"score":51,"typology":"human"}}],"path":"/human"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"rule-client-typology-trigger-several-constraints","rank":0,"source":{"client_typology":[{"greater_than":{"score":153,"typology":"ai_crawler"}},{"lower_than":{"score":51,"typology":"human"}}],"path":"/both"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"rule-client-typology-trigger-unknown-constraint","rank":0,"source":{"client_typology":[{"between":{"max":255,"min":0,"typology":"human"}}],"path":"/unknown"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_4);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_client_typology_trigger_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/crawler"#), r#"/crawler"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"ai_crawler":154}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_client_typology_trigger_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/crawler"#), r#"/crawler"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"ai_crawler":153}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_client_typology_trigger_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/crawler"#), r#"/crawler"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_client_typology_trigger_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/crawler"#), r#"/crawler"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"human":255}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_client_typology_trigger_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/human"#), r#"/human"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"human":50}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_client_typology_trigger_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/human"#), r#"/human"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"human":51}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_client_typology_trigger_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/both"#), r#"/both"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"ai_crawler":200,"human":10}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_client_typology_trigger_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/both"#), r#"/both"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"ai_crawler":200,"human":51}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_client_typology_trigger_9() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_client_typology_trigger();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/unknown"#), r#"/unknown"#.to_string(),None,None,None,None,None);
    request.enrichment = Some(serde_json::from_str(r#"{"client_typology": {"version": "", "common": "", "scores": {"human":100}}}"#).expect("cannot deserialize"));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_date_trigger_after() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-after","rank":0,"source":{"datetime":[["2020-01-01T00:00:00+00:00",null]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_after_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_after();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_after_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_after_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_after_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_date_trigger_before() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-before","rank":0,"source":{"datetime":[[null,"2020-01-01T00:00:00+00:00"]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_before_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_before();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_before_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_before_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_before_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_before_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-08-31T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_date_trigger_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-between","rank":0,"source":{"datetime":[["2020-01-01T00:00:00+00:00","2020-01-15T00:00:00+00:00"]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_between();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-10T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_between_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_date_trigger_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-equals","rank":0,"source":{"datetime":[["2020-01-01T00:00:00+00:00","2020-01-01T23:59:59+00:00"]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_equals();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_equals_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_equals();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-02T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_date_trigger_multiple() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-multiple","rank":0,"source":{"datetime":[[null,"2023-03-01T15:07:00+00:00"],["2023-03-31T00:12:00+00:00",null]],"path":"/foo","time":[["15:20:30",null]],"weekdays":["Sunday"]},"status_code":410}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_multiple_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_multiple();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-26T22:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 410);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_multiple_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_multiple();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-04-16T17:42:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 410);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_multiple_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_multiple();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-03-12T22:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_multiple_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_multiple();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-24T22:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_multiple_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_multiple();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-26T12:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_date_trigger_not_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-not-between","rank":0,"source":{"datetime":[[null,"2020-01-01T00:00:00+00:00"],["2020-01-15T00:00:00+00:00",null]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_not_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_between();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_not_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_not_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-10T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_not_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T12:00:01+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_not_between_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_date_trigger_not_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-not-equals","rank":0,"source":{"datetime":[[null,"2020-01-01T00:00:00+00:00"],["2020-01-02T00:00:00+00:00",null]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_not_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_not_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_equals();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_not_equals_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_not_equals();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-02T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_date_trigger_weekdays() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-date-trigger-weekdays","rank":0,"source":{"path":"/foo","weekdays":["Sunday","Monday"]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_date_trigger_weekdays_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_weekdays();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-19T17:56:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_weekdays_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_weekdays();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-20T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_date_trigger_weekdays_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_weekdays();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-23T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_date_trigger_weekdays_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_date_trigger_weekdays();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2023-02-18T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_datetime_trigger_after() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-datetime-trigger-after","rank":0,"source":{"datetime":[["2020-01-01T00:00:00+00:00",null]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_datetime_trigger_after_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_after();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_after_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_after_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_after_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_datetime_trigger_before() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-datetime-trigger-before","rank":0,"source":{"datetime":[[null,"2020-01-01T00:00:00+00:00"]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_datetime_trigger_before_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_before();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_before_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_before_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_before_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_before_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-08-31T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_datetime_trigger_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-datetime-trigger-between","rank":0,"source":{"datetime":[["2020-01-01T00:00:00+00:00","2020-01-15T00:00:00+00:00"]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_datetime_trigger_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_between();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-10T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_between_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_datetime_trigger_not_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-datetime-trigger-not-between","rank":0,"source":{"datetime":[[null,"2020-01-01T00:00:00+00:00"],["2020-01-15T00:00:00+00:00",null]],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_datetime_trigger_not_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_not_between();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_not_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T00:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_not_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-10T14:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_datetime_trigger_not_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T12:00:01+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_datetime_trigger_not_between_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_datetime_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2019-12-31T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_header_regex() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-multiple-headers","markers":[{"name":"marker","regex":"^(ES|FR|IT)$"}],"rank":0,"source":{"headers":[{"name":"X-GeoIP","type":"match_regex","value":"@marker"}],"path":"/test"},"status_code":302,"target":"/es"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_header_regex_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_header_regex();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_header_regex_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_header_regex();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-GeoIP"#.to_string(), r#"EN"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_header_regex_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_header_regex();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-GeoIP"#.to_string(), r#"FR"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/es"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_host_default_port() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-with-default-https-port","rank":0,"source":{"host":"example.org","path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_host_default_port_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_default_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_host_default_port_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_default_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org:443"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_host_default_port_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_default_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org:8080"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_host_port() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-with-host-port","rank":0,"source":{"host":"example.org:8080","path":"/foo"},"status_code":302,"target":"http://example.org:8081/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_host_port_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_host_port_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org:4040"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_host_port_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_host_port();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),Some(r#"example.org:8080"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"http://example.org:8081/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-in-range","rank":0,"source":{"ips":[{"in_range":"192.168.0.0/24"},{"in_range":"172.12.0.0/24"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-not-in-range","rank":0,"source":{"ips":[{"not_in_range":"10.0.0.0/24"}],"path":"/foo2"},"status_code":302,"target":"/bar2"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.1.12"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.12"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"172.12.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),None,None,None,r#"192.168.1.12"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo2"#), r#"/foo2"#.to_string(),None,None,None,r#"10.0.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_ip_trigger_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"192.168.0.1"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_greater_than() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"192.169.0.0/16"},{"in_range":"192.170.0.0/15"},{"in_range":"192.172.0.0/14"},{"in_range":"192.176.0.0/12"},{"in_range":"192.192.0.0/10"},{"in_range":"193.0.0.0/8"},{"in_range":"194.0.0.0/7"},{"in_range":"196.0.0.0/6"},{"in_range":"200.0.0.0/5"},{"in_range":"208.0.0.0/4"},{"in_range":"224.0.0.0/3"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_greater_than_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_greater_than_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.180.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_greater_than_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"200.168.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_greater_than_or_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"192.168.255.255/32"},{"in_range":"192.169.0.0/16"},{"in_range":"192.170.0.0/15"},{"in_range":"192.172.0.0/14"},{"in_range":"192.176.0.0/12"},{"in_range":"192.192.0.0/10"},{"in_range":"193.0.0.0/8"},{"in_range":"194.0.0.0/7"},{"in_range":"196.0.0.0/6"},{"in_range":"200.0.0.0/5"},{"in_range":"208.0.0.0/4"},{"in_range":"224.0.0.0/3"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_greater_than_or_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_greater_than_or_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.180.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_greater_than_or_equals_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_greater_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"200.168.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_in_range() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"192.168.0.0/24"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_in_range_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_in_range();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.1.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_in_range_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_in_range();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_less_than() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"0.0.0.0/1"},{"in_range":"128.0.0.0/2"},{"in_range":"192.0.0.0/9"},{"in_range":"192.128.0.0/11"},{"in_range":"192.160.0.0/13"},{"in_range":"192.168.0.0/32"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_less_than_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_less_than_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_less_than_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"10.168.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_less_than_or_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"in_range":"0.0.0.0/1"},{"in_range":"128.0.0.0/2"},{"in_range":"192.0.0.0/9"},{"in_range":"192.128.0.0/11"},{"in_range":"192.160.0.0/13"},{"in_range":"192.168.0.0/31"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_less_than_or_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_less_than_or_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_ip_trigger_less_than_or_equals_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_less_than_or_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"10.168.0.0"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_not_equals() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"not_in_range":"192.168.0.1"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_not_equals_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_not_equals_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_equals();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_not_in_range() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-equals","rank":0,"source":{"ips":[{"not_in_range":"192.168.0.0/24"}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_not_in_range_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_in_range();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.0.2"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_not_in_range_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_in_range();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.1.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_ip_trigger_not_one_of() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-ip-trigger-not-one-of","rank":0,"source":{"ips":[{"not_one_of":["192.168.1.1","203.0.113.42"]}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_ip_trigger_not_one_of_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_one_of();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"192.168.1.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_not_one_of_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_one_of();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"203.0.113.42"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_ip_trigger_not_one_of_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_ip_trigger_not_one_of();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,r#"10.0.0.1"#.to_string().parse().ok(),None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_methods_trigger() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-exclude-methods","rank":0,"source":{"exclude_methods":true,"methods":["GET","POST"],"path":"/exclude-methods"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-include-methods","rank":0,"source":{"methods":["GET","POST"],"path":"/include-methods"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_methods_trigger_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_methods_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/include-methods"#), r#"/include-methods"#.to_string(),None,None,Some(r#"GET"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_methods_trigger_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_methods_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/include-methods"#), r#"/include-methods"#.to_string(),None,None,Some(r#"HEAD"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_methods_trigger_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_methods_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/exclude-methods"#), r#"/exclude-methods"#.to_string(),None,None,Some(r#"GET"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_methods_trigger_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_methods_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/exclude-methods"#), r#"/exclude-methods"#.to_string(),None,None,Some(r#"HEAD"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_multiple_headers() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-multiple-headers","rank":0,"source":{"headers":[{"name":"X-Foo","type":"is_defined","value":null},{"name":"X-Bar","type":"is_defined","value":null}],"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_multiple_headers_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_multiple_headers();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_multiple_headers_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_multiple_headers();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Foo"#.to_string(), r#"foo"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_multiple_headers_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_multiple_headers();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Bar"#.to_string(), r#"bar"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_multiple_headers_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_multiple_headers();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Foo"#.to_string(), r#"foo"#.to_string(), false);
    request.add_header(r#"X-Bar"#.to_string(), r#"bar"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_query_with_pipe() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"0_host-path-query-pipe-urlencoded","rank":0,"source":{"host":"example.org","path":"/query-pipe","query":"foo=bar%7Cbaz"},"status_code":301,"target":"/target-urlencoded"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"1_host-path-query-pipe","rank":0,"source":{"host":"example.org","path":"/query-pipe","query":"foo=bar|baz"},"status_code":301,"target":"/target"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_query_with_pipe_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_pipe();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-pipe?foo=bar|baz"#), r#"/query-pipe?foo=bar|baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target-urlencoded"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_query_with_pipe_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_pipe();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-pipe?foo=bar%7Cbaz"#), r#"/query-pipe?foo=bar%7Cbaz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target-urlencoded"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_query_with_pipe_2() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"host-path-query-pipe","rank":0,"source":{"host":"example.org","path":"/query-pipe","query":"foo=bar|baz"},"status_code":301,"target":"/target"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_query_with_pipe_2_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_pipe_2();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-pipe?foo=bar|baz"#), r#"/query-pipe?foo=bar|baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_query_with_pipe_2_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_pipe_2();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-pipe?foo=bar%7Cbaz"#), r#"/query-pipe?foo=bar%7Cbaz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_query_with_plus() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"host-path-query-double-quotes","rank":0,"source":{"host":"example.org","path":"/query-plus","query":"foo=bar+baz"},"status_code":301,"target":"/target"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_query_with_plus_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_plus();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-plus?foo=bar%2Bbaz"#), r#"/query-plus?foo=bar%2Bbaz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_query_with_plus_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_plus();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-plus?foo=bar+baz"#), r#"/query-plus?foo=bar+baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_query_with_plus_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_plus();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-plus?foo=bar baz"#), r#"/query-plus?foo=bar baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_query_with_plus_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_plus();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-plus?foo=bar%20baz"#), r#"/query-plus?foo=bar%20baz"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_query_with_plus_2() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"host-path-query-double-quotes","markers":[{"name":"marker","regex":".+?bar.+?"}],"rank":0,"source":{"path":"/query-plus","query":"@marker"},"status_code":301,"target":"/target?@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_query_with_plus_2_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_query_with_plus_2();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/query-plus?foo=bar%2Bbaz"#), r#"/query-plus?foo=bar%2Bbaz"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target?foo=bar%2Bbaz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_querystring() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"host-path-query-double-quotes","rank":0,"source":{"host":"example.org","path":"/host-path-query","query":"foo&bar=yolo"},"status_code":301,"target":"/target"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_querystring_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/host-path-query?foo&bar=yolo"#), r#"/host-path-query?foo&bar=yolo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_querystring_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_querystring();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/host-path-query?foo=&bar=yolo"#), r#"/host-path-query?foo=&bar=yolo"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_response_status_codes_trigger() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-exclude-status-codes","rank":0,"source":{"exclude_response_status_codes":true,"path":"/exclude-status-codes","response_status_codes":[200,201]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-include-status-codes","rank":0,"source":{"path":"/include-status-codes","response_status_codes":[200,201]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_response_status_codes_trigger_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_response_status_codes_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/include-status-codes"#), r#"/include-status-codes"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 200;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_response_status_codes_trigger_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_response_status_codes_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/include-status-codes"#), r#"/include-status-codes"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 400;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_response_status_codes_trigger_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_response_status_codes_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/exclude-status-codes"#), r#"/exclude-status-codes"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 200;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_response_status_codes_trigger_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_response_status_codes_trigger();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/exclude-status-codes"#), r#"/exclude-status-codes"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 400;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_sampling() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-sampled-0","rank":0,"source":{"path":"/foo","sampling":50},"status_code":302,"target":"/foo2"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-sampled-100","rank":0,"source":{"path":"/bar","sampling":50},"status_code":302,"target":"/bar2"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_sampling_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_sampling();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,Some(false));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_sampling_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_sampling();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,None,None,Some(true));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_skipped_query_parameters() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-1","rank":0,"source":{"path":"/source"},"status_code":301,"target":"/target"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-2","rank":0,"source":{"path":"/source","query":"toto=tata"},"status_code":301,"target":"/target?tutu=titi"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_skipped_query_parameters_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_skipped_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_skipped_query_parameters_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_skipped_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source?utm_source=test"#), r#"/source?utm_source=test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target?utm_source=test"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_skipped_query_parameters_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_skipped_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source?toto=tata"#), r#"/source?toto=tata"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target?tutu=titi"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_skipped_query_parameters_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_skipped_query_parameters();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source?toto=tata&utm_source=test&utm_content=test"#), r#"/source?toto=tata&utm_source=test&utm_content=test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target?tutu=titi&utm_content=test&utm_source=test"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_time_trigger_after() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-time-trigger-after","rank":0,"source":{"path":"/foo","time":[["15:20:00",null]]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_time_trigger_after_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_after_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T15:21:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_after_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_after_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_after();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T15:21:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_time_trigger_before() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-time-trigger-before","rank":0,"source":{"path":"/foo","time":[[null,"15:20:00"]]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_time_trigger_before_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_before_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T15:21:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_before_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T14:30:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_before_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_before();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T15:21:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_time_trigger_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-time-trigger-between","rank":0,"source":{"path":"/foo","time":[["14:30:00","15:00:00"]]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_time_trigger_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:40:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-10-15T14:55:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T13:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T16:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

fn setup_rule_time_trigger_not_between() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-time-trigger-not-between","rank":0,"source":{"path":"/foo","time":[[null,"14:30:00"],["15:00:00",null]]},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_time_trigger_not_between_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T14:40:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_not_between_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-10-15T14:55:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_time_trigger_not_between_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-01T13:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_time_trigger_not_between_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_time_trigger_not_between();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    request.set_created_at(Some(r#"2020-01-15T16:00:00+00:00"#.to_string()));
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_header() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-header-marker","markers":[{"name":"marker","regex":"(?:f.+?)"}],"rank":0,"source":{"headers":[{"name":"X-Test-Marker","type":"match_regex","value":"@marker"}],"path":"/test"},"status_code":302,"target":"/baz/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-header-not-existing","rank":0,"source":{"headers":[{"name":"X-Test","type":"is_not_defined","value":null},{"name":"X-Test-Marker","type":"is_not_defined","value":null}],"path":"/test"},"status_code":302,"target":"/bor"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"rule-header-static","rank":0,"source":{"headers":[{"name":"X-Test","type":"contains","value":"foo"}],"path":"/test"},"status_code":302,"target":"/baz"}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_header_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bor"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_header_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Test"#.to_string(), r#"foo"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/baz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_header_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Test-Marker"#.to_string(), r#"foo"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/baz/foo"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_header_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Test-Marker"#.to_string(), r#"unknown"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_with_header_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test"#), r#"/test"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Test-Marker"#.to_string(), r#"unknown"#.to_string(), false);
    request.add_header(r#"X-Test-Marker"#.to_string(), r#"foofoo"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/baz/foofoo"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_method() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-method-post","rank":0,"source":{"methods":["POST"],"path":"/foo"},"status_code":302,"target":"/baz"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-multiple-methods","rank":0,"source":{"methods":["PUT","POST"],"path":"/bar"},"status_code":302,"target":"/bor"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_method_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,Some(r#"GET"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_with_method_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,Some(r#"GET"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), false);
    assert_eq!(!routes_traces.is_empty(), false);

}

#[test]
fn test_rule_with_method_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,Some(r#"POST"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/baz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_method_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,Some(r#"PUT"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bor"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_method_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,Some(r#"POST"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bor"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_quotes() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"host-path-query-double-quotes","rank":0,"source":{"host":"example.org","path":"/host-path-query-double-quotes","query":"gender.nl-NL=Dames%22,%22Heren%22,%22Kinderens"},"status_code":301,"target":"/target?gender=Dames&gender=Heren&gender=Kinderen"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_quotes_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_quotes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/host-path-query-double-quotes?gender.nl-NL=Dames%22,%22Heren%22,%22Kinderens"#), r#"/host-path-query-double-quotes?gender.nl-NL=Dames%22,%22Heren%22,%22Kinderens"#.to_string(),Some(r#"example.org"#.to_string()),Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target?gender=Dames&gender=Heren&gender=Kinderen"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_response_status_codes() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-404","rank":0,"source":{"path":"/foo","response_status_codes":[404]},"status_code":302,"target":"/baz"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-404-402","rank":0,"source":{"path":"/bar","response_status_codes":[400,402]},"status_code":302,"target":"/bor"}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"id":"rule-A-404","rank":10,"source":{"path":"/something","response_status_codes":[404]},"status_code":302,"target":"/A-target"}"#).expect("cannot deserialize");
    router.insert(route_3);

    let route_4: Rule = serde_json::from_str(r#"{"id":"rule-B","rank":100,"source":{"path":"/something"},"status_code":302,"target":"/B-target"}"#).expect("cannot deserialize");
    router.insert(route_4);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_response_status_codes_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 200;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 200;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 404;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/baz"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 400;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bor"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/bar"#), r#"/bar"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 402;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bor"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/something"#), r#"/something"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 404;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/A-target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_7() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/something"#), r#"/something"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 200;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/B-target"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_response_status_codes_8() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_response_status_codes();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/something"#), r#"/something"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_slash() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"rule-with-slash","rank":0,"source":{"path":"/foo/"},"status_code":302,"target":"/bar/"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"rule-without-slash","rank":0,"source":{"path":"/foo"},"status_code":302,"target":"/bar"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_slash_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_slash();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo"#), r#"/foo"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_slash_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_slash();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/foo/"#), r#"/foo/"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/bar/"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_rule_with_space() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"exact","rank":1,"source":{"path":"/seksuele opvoeding"},"status_code":302,"target":"/exact"}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"query-space","rank":1,"source":{"path":"/seksuele opvoeding","query":"query=with space"},"status_code":302,"target":"/query-space"}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_rule_with_space_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_space();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/seksuele opvoeding"#), r#"/seksuele opvoeding"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/exact"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_space_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_space();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/seksuele%20opvoeding"#), r#"/seksuele%20opvoeding"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/exact"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_space_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_space();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/seksuele opvoeding?query=with space"#), r#"/seksuele opvoeding?query=with space"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/query-space"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_space_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_space();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/seksuele opvoeding?query=with+space"#), r#"/seksuele opvoeding?query=with+space"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/query-space"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_rule_with_space_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_rule_with_space();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/seksuele%20opvoeding?query=with space"#), r#"/seksuele%20opvoeding?query=with space"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/query-space"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_body_html() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"replace","css_selector":"","element_tree":["html","body","h2"],"value":"<h2>@var1</h2>"},{"action":"replace","css_selector":"","element_tree":["html","body","h3"],"value":"<h3>@var2</h3>"}],"id":"variable-body-html","rank":0,"source":{"path":"/source"},"variables":[{"name":"var1","type":{"html_body":{"default":"Foo","selector":"body > h1"}}},{"name":"var2","type":"request_path"}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_body_html_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_body_html();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h1>H1</h1><h2>H2</h2><h3>H3</h3></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h1>H1</h1><h2>H1</h2><h3>/source</h3></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_body_html_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_body_html();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h2>H2</h2></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>Foo</h2></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_body_html_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_body_html();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h2>H2</h2><h1>H1</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>H1</h2><h1>H1</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_body_html_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_body_html();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/source"#), r#"/source"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"<html><body><h2>H2</h2><h1>H1</h1><h1>H1V2</h1></body></html>"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"<html><body><h2>H1V2</h2><h1>H1</h1><h1>H1V2</h1></body></html>"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_log_tags() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"variable-log-tags","log_tags":["lang:@lang","static"],"rank":0,"source":{"path":"/variable/log-tags"},"variables":[{"name":"lang","type":{"request_header":{"default":null,"name":"X-Lang"}}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_log_tags_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_log_tags();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/log-tags"#), r#"/variable/log-tags"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Lang"#.to_string(), r#"fr"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"lang:fr"#.to_string(), r#"static"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_variable_log_tags_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_log_tags();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/log-tags"#), r#"/variable/log-tags"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Lang"#.to_string(), r#"pt BR/ext"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"lang:pt-BR-ext"#.to_string(), r#"static"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_variable_log_tags_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_log_tags();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/log-tags"#), r#"/variable/log-tags"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"static"#.to_string(), ] as Vec<String>);
}

fn setup_variable_marker() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?"}],"rank":0,"source":{"path":"/camelize/from/@marker"},"status_code":302,"target":"/camelize/target/@var_marker_1","variables":[{"name":"var_marker_1","transformers":[{"options":null,"type":"camelize"}],"type":{"marker":"marker"}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_marker_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_marker_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/Hello-poney"#), r#"/camelize/from/Hello-poney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_marker_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/HelloPoney"#), r#"/camelize/from/HelloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_marker_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/hello-pOney"#), r#"/camelize/from/hello-pOney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/helloPOney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_marker_legacy() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?"}],"rank":0,"source":{"path":"/camelize/from/@marker"},"status_code":302,"target":"/camelize/@marker/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_marker_legacy_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker_legacy();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/helloPoney/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_marker_legacy_1() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?"}],"rank":0,"source":{"host":"","path":"/camelize/from/@marker","query":""},"status_code":302,"target":"/camelize/@marker/target/@marker"}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_marker_legacy_1_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker_legacy_1();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/helloPoney/target/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_marker_order() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?"}],"rank":0,"source":{"path":"/camelize/from/@marker"},"status_code":302,"target":"/camelize/@var/@var2/target/@var3","variables":[{"name":"var3","type":"request_host"},{"name":"var2","type":"request_scheme"},{"name":"var","type":{"marker":"marker"}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_marker_order_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker_order();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),Some(r#"test.com"#.to_string()),Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/helloPoney/https/target/test.com"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_marker_transformer() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","markers":[{"name":"marker","regex":"([\\p{Ll}\\p{Lu}\\p{Lt}]|\\-)+?","transformers":[{"options":{"from":"0","to":"5"},"type":"slice"}]}],"rank":0,"source":{"path":"/camelize/from/@marker"},"status_code":302,"target":"/camelize/target/@var_marker_1","variables":[{"name":"var_marker_1","transformers":[{"options":null,"type":"uppercase"}],"type":{"marker":"marker"}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"enum-variable-transformer-rule","markers":[{"name":"marker","regex":"(dog|fish|cat)","transformers":[{"options":null,"type":"lowercase"}]}],"rank":0,"source":{"path":"/test/@marker"},"status_code":301,"target":"/@var","variables":[{"name":"var","transformers":[{"options":null,"type":"uppercase"}],"type":{"marker":"marker"}}]}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_marker_transformer_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker_transformer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/camelize/from/helloPoney"#), r#"/camelize/from/helloPoney"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/camelize/target/HELLO"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_marker_transformer_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_marker_transformer();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/test/dog"#), r#"/test/dog"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 301);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/DOG"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_request_header() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","rank":0,"source":{"path":"/variable/request-header"},"status_code":302,"target":"/target/request-header/@var1","variables":[{"name":"var1","type":{"request_header":{"default":"Foo","name":"X-Request-Header"}}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_header_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Request-Header"#.to_string(), r#"helloPoney"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/helloPoney"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_request_header_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/Foo"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_request_header_filter() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"variable-request-header-filter","rank":0,"request_header_filters":[{"action":"override","header":"X-Backend-Lang","value":"lang-@lang"}],"source":{"path":"/variable/request-header-filter"},"variables":[{"name":"lang","type":{"request_header":{"default":"en","name":"X-Lang"}}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"id":"variable-request-header-filter-response-header","rank":0,"request_header_filters":[{"action":"override","header":"X-Backend-Route","value":"@lang-@route"}],"source":{"path":"/variable/request-header-filter/response-header"},"variables":[{"name":"lang","type":{"request_header":{"default":"en","name":"X-Lang"}}},{"name":"route","type":{"response_header":{"default":"none","name":"X-Route"}}}]}"#).expect("cannot deserialize");
    router.insert(route_2);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_header_filter_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_header_filter();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header-filter"#), r#"/variable/request-header-filter"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Lang"#.to_string(), r#"fr"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-Lang"#.to_string(), r#"fr"#.to_string()), (r#"X-Backend-Lang"#.to_string(), r#"lang-fr"#.to_string()), ] as Vec<(String, String)>);
}

#[test]
fn test_variable_request_header_filter_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_header_filter();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header-filter"#), r#"/variable/request-header-filter"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-Backend-Lang"#.to_string(), r#"lang-en"#.to_string()), ] as Vec<(String, String)>);
}

#[test]
fn test_variable_request_header_filter_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_header_filter();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header-filter/response-header"#), r#"/variable/request-header-filter/response-header"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Lang"#.to_string(), r#"fr"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let backend_request_headers: Vec<(String, String)> = action.filter_request_headers(request_configured.headers.clone(), None).into_iter().map(|h| (h.name, h.value)).collect();
    assert_eq!(backend_request_headers, vec![(r#"X-Lang"#.to_string(), r#"fr"#.to_string()), (r#"X-Backend-Route"#.to_string(), r#"fr-none"#.to_string()), ] as Vec<(String, String)>);
}

fn setup_variable_request_host() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","rank":0,"source":{"path":"/variable/request-header"},"status_code":302,"target":"/target/request-header/@var1","variables":[{"name":"var1","type":"request_host"}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_host_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_host();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),Some(r#"example.com"#.to_string()),None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/example.com"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_request_method() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","rank":0,"source":{"path":"/variable/request-header"},"status_code":302,"target":"/target/request-header/@var1","variables":[{"name":"var1","type":"request_method"}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_method_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,None,Some(r#"GET"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/GET"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_request_method_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_method();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,None,Some(r#"POST"#.to_string()),None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/POST"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_request_path() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","rank":0,"source":{"path":"/variable/request-header"},"status_code":302,"target":"/target/request-header@var1","variables":[{"name":"var1","type":"request_path"}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_path_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_path();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/variable/request-header"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_request_scheme() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"id":"camelize-rule","rank":0,"source":{"path":"/variable/request-header"},"status_code":302,"target":"/target/request-header/@var1","variables":[{"name":"var1","type":"request_scheme"}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_request_scheme_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_scheme();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,Some(r#"https"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/https"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

#[test]
fn test_variable_request_scheme_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_request_scheme();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/request-header"#), r#"/variable/request-header"#.to_string(),None,Some(r#"http"#.to_string()),None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 302);
    let headers = action.filter_headers(Vec::new(), response_status_code, false, None);
    assert_eq!(headers.len(), 1);

    let target_header = headers.first().unwrap();
    assert_eq!(target_header.name, "Location");
    assert_eq!(target_header.value, r#"/target/request-header/http"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}

fn setup_variable_response_header() -> Router<Rule> {
    let config: RouterConfig = serde_json::from_str(r#"{"always_match_any_host":false,"ignore_all_query_parameters":false,"ignore_header_case":false,"ignore_host_case":false,"ignore_marketing_query_params":true,"ignore_path_and_query_case":false,"ignore_query_param_order":true,"marketing_query_params":["utm_source","utm_medium","utm_campaign","utm_term","utm_content"],"pass_marketing_query_params_to_target":true}"#).expect("cannot deserialize");
    let mut router = Router::<Rule>::from_config(config);

    let route_1: Rule = serde_json::from_str(r#"{"body_filters":[{"action":"append_text","content":" v@version"}],"id":"variable-response-header-body","rank":0,"source":{"path":"/variable/response-header/body"},"variables":[{"name":"version","type":{"response_header":{"default":"unknown","name":"X-Version"}}}]}"#).expect("cannot deserialize");
    router.insert(route_1);

    let route_2: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"add","header":"X-Cache-Status","value":"@cache-@lang"}],"id":"variable-response-header-copy","rank":0,"source":{"path":"/variable/response-header/copy"},"variables":[{"name":"cache","transformers":[{"options":null,"type":"uppercase"}],"type":{"response_header":{"default":"miss","name":"X-Backend-Cache"}}},{"name":"lang","type":{"request_header":{"default":"en","name":"X-Lang"}}}]}"#).expect("cannot deserialize");
    router.insert(route_2);

    let route_3: Rule = serde_json::from_str(r#"{"header_filters":[{"action":"remove","header":"X-Route","value":""}],"id":"variable-response-header-tag-and-drop","log_tags":["route:@route"],"rank":0,"source":{"path":"/variable/response-header/route"},"variables":[{"name":"route","type":{"response_header":{"default":null,"name":"X-Route"}}}]}"#).expect("cannot deserialize");
    router.insert(route_3);

    router.cache(Some(100));
    router
}


#[test]
fn test_variable_response_header_1() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/route"#), r#"/variable/response-header/route"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Route"#.to_string(),
        value: r#"app_pricing"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get(r#"X-Route"#);

    assert!(value.is_none());

    assert_eq!(action.get_log_tags(response_status_code, None), vec![r#"route:app_pricing"#.to_string(), ] as Vec<String>);
}

#[test]
fn test_variable_response_header_2() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/route"#), r#"/variable/response-header/route"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    assert_eq!(action.get_log_tags(response_status_code, None), vec![] as Vec<String>);
}

#[test]
fn test_variable_response_header_3() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let mut request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/copy"#), r#"/variable/response-header/copy"#.to_string(),None,None,None,None,None);
    request.add_header(r#"X-Lang"#.to_string(), r#"fr"#.to_string(), false);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"x-backend-cache"#.to_string(),
        value: r#"hit"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Cache-Status"#).iter().find(|x| x.as_str() == r#"HIT-fr"#);

    assert!(value.is_some());

}

#[test]
fn test_variable_response_header_4() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/copy"#), r#"/variable/response-header/copy"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let response_headers = Vec::new();

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Cache-Status"#).iter().find(|x| x.as_str() == r#"MISS-en"#);

    assert!(value.is_some());

}

#[test]
fn test_variable_response_header_5() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/body"#), r#"/variable/response-header/body"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[Header { name: r#"X-Version"#.to_string(), value: r#"42"#.to_string() }, ], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"Content"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"Content v42"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
    let mut response_headers = Vec::new();

    response_headers.push(Header {
        name: r#"X-Version"#.to_string(),
        value: r#"42"#.to_string(),
    });

    let filtered_headers = action.filter_headers(response_headers, response_status_code, false, None);
    let header_map = Header::create_header_map(filtered_headers);

    let value = header_map.get_all(r#"X-Version"#).iter().find(|x| x.as_str() == r#"42"#);

    assert!(value.is_some());

}

#[test]
fn test_variable_response_header_6() {
    let _ = tracing_subscriber::fmt::try_init();

    let router = setup_variable_response_header();
    let default_config = RouterConfig::default();
    let request = Request::new(PathAndQueryWithSkipped::from_config(&default_config, r#"/variable/response-header/body"#), r#"/variable/response-header/body"#.to_string(),None,None,None,None,None);
    
    let request_configured = Request::rebuild_with_config(&router.config, &request);
    let matched = router.match_request(&request_configured);
    let traces = router.trace_request(&request_configured);
    let routes_traces = Trace::<Rule>::get_routes_from_traces(&traces);

    assert_eq!(!matched.is_empty(), true);
    assert_eq!(!routes_traces.is_empty(), true);

    let mut action = Action::from_routes_rule(matched, &request_configured, None);
    let response_status_code = 0;

    let action_status_code = action.get_status_code(response_status_code, None);
    assert_eq!(action_status_code, 0);
    let body_filter_opt = action.create_filter_body(response_status_code, &[], None);
    assert_eq!(body_filter_opt.is_some(), true);

    let mut body_filter = body_filter_opt.unwrap();

    let mut new_body = body_filter.filter(r#"Content"#.as_bytes().to_vec(), None);
    new_body.extend(body_filter.end(None));
    assert_eq!(&String::from_utf8(new_body).unwrap(), r#"Content vunknown"#);
    assert_eq!(action.should_log_request(true, response_status_code, None), true);
}


}
