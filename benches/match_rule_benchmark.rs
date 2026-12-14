#[macro_use]
extern crate criterion;

use std::{cell::RefCell, fs::File, rc::Rc};

use criterion::{BenchmarkId, Criterion};
use flate2::read::GzDecoder;
use redirectionio::{
    RouterConfig,
    action::{Action, UnitTrace},
    api::{Rule, RulesMessage},
    http::{ClientTypologyEnrichment, Enrichment, Request},
    router::Router,
};

fn create_router(filename: String, config: &RouterConfig) -> Router<Rule> {
    let content_gzip = File::open(filename.clone()).expect("Cannot open file");
    let rules: RulesMessage = serde_json::from_reader(GzDecoder::new(content_gzip)).expect("Cannot deserialize");
    let mut router = Router::<Rule>::from_config(config.clone());

    for rule in rules.rules {
        router.insert(rule)
    }

    router
}

fn no_match_bench(c: &mut Criterion) {
    let files = vec![
        "../bench-files/large-rules-1k.json.gz".to_string(),
        "../bench-files/large-rules-10k.json.gz".to_string(),
        "../bench-files/large-rules-50k.json.gz".to_string(),
        "../bench-files/large-rules-150k.json.gz".to_string(),
        "../bench-files/large-rules-200k.json.gz".to_string(),
        "../bench-files/large-rules-210k.json.gz".to_string(),
    ];

    let mut group = c.benchmark_group("no_match");
    group.sample_size(10);

    for filename in files {
        let config = RouterConfig::default();
        let router = create_router(filename.clone(), &config);
        let request = Request::from_config(&config, "/no-match".to_string(), None, None, None, None, None);

        group.bench_with_input(BenchmarkId::from_parameter(filename.clone()), &filename, |b, _f| {
            b.iter(|| {
                router.match_request(&request);
            });
        });
    }

    group.finish();
}

fn no_match_cache_bench(c: &mut Criterion) {
    let files = vec![
        "../bench-files/large-rules-1k.json.gz".to_string(),
        "../bench-files/large-rules-10k.json.gz".to_string(),
        "../bench-files/large-rules-50k.json.gz".to_string(),
        "../bench-files/large-rules-150k.json.gz".to_string(),
        "../bench-files/large-rules-200k.json.gz".to_string(),
        "../bench-files/large-rules-210k.json.gz".to_string(),
    ];

    let mut group = c.benchmark_group("no_match_cache");
    group.sample_size(10);

    for filename in files {
        let config = RouterConfig::default();
        let mut router = create_router(filename.clone(), &config);
        let request = Request::from_config(&config, "/no-match".to_string(), None, None, None, None, None);

        router.cache(None);

        group.bench_with_input(BenchmarkId::from_parameter(filename.clone()), &filename, |b, _f| {
            b.iter(|| {
                router.match_request(&request);
            });
        });
    }

    group.finish();
}

fn match_rule_in_200k(c: &mut Criterion) {
    let config = RouterConfig::default();
    let mut router = create_router("../bench-files/large-rules-200k.json.gz".to_string(), &config);
    let request = Request::from_config(
        &config,
        "/sites/default/files/image-gallery/lowtideonuseppaimage000000edited_0.jpg".to_string(),
        Some("usharbors.com".to_string()),
        None,
        None,
        None,
        None,
    );

    router.cache(None);

    let mut group = c.benchmark_group("match_rule_in_200k");
    group.sample_size(10);

    group.bench_function("match_rule_in_200k", |b| {
        b.iter(|| {
            router.match_request(&request);
        });
    });

    group.finish();
}

fn match_client_typology_rule_in_200k(c: &mut Criterion) {
    let config = RouterConfig::default();
    let mut router = create_router("../bench-files/large-rules-200k.json.gz".to_string(), &config);
    let path = "/sites/default/files/image-gallery/lowtideonuseppaimage000000edited_0.jpg";

    router.insert(
        Rule::from_json(&format!(
            r#"{{"id":"client-typology","rank":0,"source":{{"host":"usharbors.com","path":"{path}","client_typology":[{{"greater_than":{{"typology":"ai_crawler","score":178}}}}]}},"target":null,"status_code":403,"body_filters":null,"header_filters":null}}"#
        ))
        .expect("Cannot deserialize"),
    );
    router.cache(None);

    let mut request = Request::from_config(&config, path.to_string(), Some("usharbors.com".to_string()), None, None, None, None);
    let without_scores = request.clone();
    request.enrichment = Some(Enrichment {
        client_typology: Some(ClientTypologyEnrichment {
            scores: [("ai_crawler".to_string(), 200), ("human".to_string(), 10)].into(),
            ..Default::default()
        }),
    });

    let mut group = c.benchmark_group("match_client_typology_rule_in_200k");
    group.sample_size(10);

    group.bench_function("with_scores", |b| {
        b.iter(|| {
            router.match_request(&request);
        });
    });
    group.bench_function("without_scores", |b| {
        b.iter(|| {
            router.match_request(&without_scores);
        });
    });

    group.finish();
}

fn build_action_rule_in_200k(c: &mut Criterion) {
    let config = RouterConfig::default();
    let mut router = create_router("../bench-files/large-rules-200k.json.gz".to_string(), &config);
    let request = Request::from_config(
        &config,
        "/sites/default/files/image-gallery/lowtideonuseppaimage000000edited_0.jpg".to_string(),
        Some("usharbors.com".to_string()),
        None,
        None,
        None,
        None,
    );

    router.cache(None);

    let mut group = c.benchmark_group("build_action_rule_in_200k");
    group.sample_size(10);

    group.bench_function("build_action_rule_in_200k", |b| {
        b.iter(|| {
            let rules = router.match_request(&request);
            let mut action = Action::from_routes_rule(rules.clone(), &request, None);

            let action_status_code = action.get_status_code(0, None);
            let (_, backend_status_code) = if action_status_code != 0 {
                (action_status_code, action_status_code)
            } else {
                // We call the backend and get a response code
                let final_status_code = action.get_status_code(200, None);
                (final_status_code, 200)
            };

            action.filter_headers(Vec::new(), backend_status_code, false, None);

            let body = "<!DOCTYPE html>
<html>
    <head>
    </head>
    <body>
    </body>
</html>";

            if let Some(mut body_filter) = action.create_filter_body(backend_status_code, &[], None) {
                body_filter.filter(body.into(), None);
                body_filter.end(None);
            }
        });
    });

    group.finish();
}

fn impact(c: &mut Criterion) {
    let config = RouterConfig::default();
    let mut router = create_router("../bench-files/large-rules-200k.json.gz".to_string(), &config);
    let request = Request::from_config(
        &config,
        "/sites/default/files/image-gallery/lowtideonuseppaimage000000edited_0.jpg".to_string(),
        Some("usharbors.com".to_string()),
        None,
        None,
        None,
        None,
    );

    router.cache(None);

    let mut group = c.benchmark_group("impact");
    group.sample_size(10);

    group.bench_function("impact", |b| {
        b.iter(|| {
            let rules = router.match_request(&request);
            let mut action = Action::from_routes_rule(rules.clone(), &request, None);
            let unit_trace = Some(Rc::new(RefCell::new(UnitTrace::default())));

            let action_status_code = action.get_status_code(0, unit_trace.clone());
            let (_, backend_status_code) = if action_status_code != 0 {
                (action_status_code, action_status_code)
            } else {
                // We call the backend and get a response code
                let final_status_code = action.get_status_code(200, unit_trace.clone());
                (final_status_code, 200)
            };

            action.filter_headers(Vec::new(), backend_status_code, false, unit_trace.clone());

            let body = "<!DOCTYPE html>
<html>
    <head>
    </head>
    <body>
    </body>
</html>";

            if let Some(mut body_filter) = action.create_filter_body(backend_status_code, &[], unit_trace.clone()) {
                body_filter.filter(body.into(), unit_trace.clone());
                body_filter.end(unit_trace.clone());
            }

            let mut unit_trace = unit_trace.unwrap().take();
            unit_trace.squash_with_target_unit_traces();
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    no_match_bench,
    no_match_cache_bench,
    match_rule_in_200k,
    match_client_typology_rule_in_200k,
    build_action_rule_in_200k,
    impact,
);
criterion_main!(benches);
