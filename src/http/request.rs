use std::{collections::BTreeMap, net::IpAddr, str::FromStr};

use chrono::{DateTime, Utc};
#[cfg(feature = "router")]
use http::Error;
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use trusted_proxies::RequestInformation;
use url::form_urlencoded::parse as parse_query;

use super::{
    enrichment::{ClientTypologyEnrichment, Enrichment},
    fingerprints::Fingerprints,
    header::Header,
    host::without_default_port,
    query::PathAndQueryWithSkipped,
};
#[cfg(feature = "router")]
use crate::api::Example;
#[cfg(feature = "router")]
use crate::http::sanitize_url;
#[cfg(feature = "router")]
use crate::router_config::RouterConfig;

const QUERY_ENCODE_SET: &AsciiSet = &CONTROLS.add(b' ').add(b'"').add(b'#').add(b'<').add(b'>');

#[derive(Serialize, Deserialize, Debug, Clone, Hash)]
pub struct Request {
    #[serde(rename = "path_and_query")]
    pub path_and_query_skipped: PathAndQueryWithSkipped,
    #[serde(rename = "path_and_query_v2")]
    pub path_and_query: Option<String>,
    pub host: Option<String>,
    pub scheme: Option<String>,
    pub method: Option<String>,
    pub headers: Vec<Header>,
    pub remote_addr: Option<IpAddr>,
    pub created_at: Option<DateTime<Utc>>,
    pub sampling_override: Option<bool>,
    #[serde(default, skip_serializing_if = "Fingerprints::is_empty")]
    pub fingerprints: Fingerprints,
    /// The address of the connection, before the trusted proxies are peeled off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer_addr: Option<IpAddr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enrichment: Option<Enrichment>,
}

impl FromStr for Request {
    type Err = http::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let http_request = http::Request::<()>::builder().uri(s).method("GET").body(())?;
        let path_and_query_str = match http_request.uri().path_and_query() {
            None => "",
            Some(path_and_query) => path_and_query.as_str(),
        };

        Ok(Request::new(
            PathAndQueryWithSkipped::from_static(path_and_query_str),
            path_and_query_str.to_string(),
            http_request.uri().authority().map(|s| s.to_string()),
            http_request.uri().scheme_str().map(|s| s.to_string()),
            None,
            None,
            None,
        ))
    }
}

impl Request {
    pub fn new(
        path_and_query_skipped: PathAndQueryWithSkipped,
        path_and_query: String,
        host: Option<String>,
        scheme: Option<String>,
        method: Option<String>,
        remote_addr: Option<IpAddr>,
        sampling_override: Option<bool>,
    ) -> Request {
        Request {
            path_and_query_skipped,
            path_and_query: Some(path_and_query),
            host: host.map(without_default_port),
            scheme,
            method,
            headers: Vec::new(),
            remote_addr,
            created_at: Some(Utc::now()),
            sampling_override,
            fingerprints: Fingerprints::default(),
            peer_addr: None,
            enrichment: None,
        }
    }

    #[cfg(feature = "router")]
    pub fn from_config(
        config: &RouterConfig,
        path_and_query: String,
        host: Option<String>,
        scheme: Option<String>,
        method: Option<String>,
        remote_addr: Option<IpAddr>,
        sampling_override: Option<bool>,
    ) -> Request {
        Request {
            path_and_query_skipped: PathAndQueryWithSkipped::from_config(config, path_and_query.as_str()),
            path_and_query: Some(path_and_query),
            host: host.map(|s| without_default_port(if config.ignore_host_case { s.to_lowercase() } else { s })),
            scheme,
            method,
            remote_addr,
            headers: Vec::new(),
            created_at: Some(Utc::now()),
            sampling_override,
            fingerprints: Fingerprints::default(),
            peer_addr: None,
            enrichment: None,
        }
    }

    #[cfg(feature = "router")]
    pub fn from_example(router_config: &RouterConfig, example: &Example) -> Result<Self, Error> {
        let method = example.method.as_deref().unwrap_or("GET");
        let url = sanitize_url(example.url.as_str());
        let http_request = http::Request::<()>::builder().uri(url.as_str()).method(method).body(())?;
        let path_and_query_str = match http_request.uri().path_and_query() {
            None => "",
            Some(path_and_query) => path_and_query.as_str(),
        };

        let mut request = Request::from_config(
            router_config,
            path_and_query_str.to_string(),
            http_request.uri().authority().map(|s| s.to_string()),
            http_request.uri().scheme_str().map(|s| s.to_string()),
            example.method.clone(),
            None,
            example.sampling_override,
        );

        for header in &example.headers {
            request.add_header(header.name.clone(), header.value.clone(), false);
        }

        if let Some(ip) = &example.ip_address {
            request.remote_addr = Some(IpAddr::from_str(ip).unwrap());
        }

        if let Some(datetime) = &example.datetime {
            request.set_created_at(Some(datetime.to_string()));
        }

        request.enrichment = example.client_typology.as_ref().map(|scores| Enrichment {
            client_typology: Some(ClientTypologyEnrichment {
                scores: scores.clone(),
                ..Default::default()
            }),
        });

        Ok(request)
    }

    #[cfg(feature = "router")]
    pub fn rebuild_with_config(config: &RouterConfig, request: &Request) -> Self {
        let original_url = match &request.path_and_query {
            Some(str) => str.as_str(),
            None => request.path_and_query_skipped.original.as_str(),
        };

        let path_and_query_skipped = PathAndQueryWithSkipped::from_config(config, original_url);
        Request {
            path_and_query_skipped,
            path_and_query: Some(original_url.to_string()),
            host: request.host.as_ref().map(|host| {
                without_default_port(if config.ignore_host_case {
                    host.to_lowercase()
                } else {
                    host.clone()
                })
            }),
            scheme: request.scheme.clone(),
            method: request.method.clone(),
            // Kept as received: the header matcher ignores their case itself, while the captcha
            // and the variables need them untouched.
            headers: request.headers.clone(),
            remote_addr: request.remote_addr,
            created_at: request.created_at,
            sampling_override: request.sampling_override,
            fingerprints: request.fingerprints.clone(),
            peer_addr: request.peer_addr,
            enrichment: request.enrichment.clone(),
        }
    }

    pub fn add_header(&mut self, name: String, value: String, ignore_case: bool) {
        self.headers.push(Header {
            name,
            value: if ignore_case { value.to_lowercase() } else { value },
        });
    }

    pub fn set_created_at(&mut self, created_at: Option<String>) {
        match created_at {
            None => (),
            Some(created_at) => match created_at.parse::<DateTime<Utc>>() {
                Ok(dt) => self.created_at = Some(dt),
                Err(err) => {
                    tracing::error!("cannot parse datetime {created_at}: {err}");
                }
            },
        };
    }

    pub fn method(&self) -> &str {
        match &self.method {
            None => "GET",
            Some(method) => method.as_str(),
        }
    }

    pub fn host(&self) -> Option<&str> {
        match &self.host {
            None => None,
            Some(host_str) => Some(host_str.as_str()),
        }
    }

    pub fn scheme(&self) -> Option<&str> {
        match &self.scheme {
            None => None,
            Some(scheme_str) => Some(scheme_str.as_str()),
        }
    }

    pub fn header_exists(&self, name: &str) -> bool {
        self.headers.iter().any(|h| h.name.eq_ignore_ascii_case(name))
    }

    pub fn set_fingerprint(&mut self, name: &str, value: &str) -> bool {
        self.fingerprints.set(name, value)
    }

    pub fn set_remote_ip(&mut self, remote_ip: IpAddr) {
        self.remote_addr = Some(remote_ip);
    }

    pub fn set_scheme(&mut self, scheme: String) {
        self.scheme = Some(scheme);
    }

    pub fn set_host(&mut self, host: String) {
        self.host = Some(without_default_port(host));
    }

    pub fn header_values(&self, name: &str) -> Vec<&str> {
        self.headers
            .iter()
            .filter(|h| h.name.eq_ignore_ascii_case(name))
            .map(|h| h.value.as_str())
            .collect()
    }

    pub fn header_value(&self, name: &str) -> Option<String> {
        let values = self.header_values(name);

        if values.is_empty() { None } else { Some(values.join(",")) }
    }

    pub fn path_and_query(&self) -> String {
        match &self.path_and_query_skipped.path_and_query_matching {
            None => self.path_and_query_skipped.path_and_query.clone(),
            Some(path) => path.clone(),
        }
    }

    pub fn build_sorted_query(query: &str) -> Option<String> {
        let hash_query: BTreeMap<_, _> = parse_query(query.as_bytes()).into_owned().collect();

        let mut query_string = "".to_string();

        for (key, value) in &hash_query {
            query_string.push_str(&utf8_percent_encode(key, QUERY_ENCODE_SET).to_string());

            if !value.is_empty() {
                query_string.push('=');
                query_string.push_str(&utf8_percent_encode(value, QUERY_ENCODE_SET).to_string());
            }

            query_string.push('&');
        }

        query_string.pop();

        if query_string.is_empty() {
            return None;
        }

        Some(query_string)
    }
}

impl RequestInformation for Request {
    fn is_host_header_allowed(&self) -> bool {
        true
    }

    fn host_header(&self) -> Option<&str> {
        self.headers
            .iter()
            .find(|header| header.name.to_lowercase() == "host")
            .map(|header| header.value.as_str())
    }

    fn authority(&self) -> Option<&str> {
        self.host()
    }

    fn forwarded(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("forwarded"))
            .map(|header| header.value.as_str())
    }

    fn x_forwarded_for(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("x-forwarded-for"))
            .map(|header| header.value.as_str())
    }

    fn x_forwarded_host(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("x-forwarded-host"))
            .map(|header| header.value.as_str())
    }

    fn x_forwarded_proto(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("x-forwarded-proto"))
            .map(|header| header.value.as_str())
    }

    fn x_forwarded_by(&self) -> impl DoubleEndedIterator<Item = &str> {
        self.headers
            .iter()
            .filter(|header| header.name.eq_ignore_ascii_case("x-forwarded-by"))
            .map(|header| header.value.as_str())
    }

    fn default_scheme(&self) -> Option<&str> {
        self.scheme()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_drops_a_default_port() {
        assert_eq!(Request::from_str("https://lacot.org:443/x").unwrap().host(), Some("lacot.org"));
        assert_eq!(Request::from_str("http://lacot.org:80/x").unwrap().host(), Some("lacot.org"));
        assert_eq!(
            Request::from_str("https://lacot.org:8443/x").unwrap().host(),
            Some("lacot.org:8443")
        );
    }

    #[test]
    fn set_host_drops_a_default_port() {
        let mut request = Request::from_str("https://lacot.org/x").unwrap();
        request.set_host("forwarded.lacot.org:443".to_string());

        assert_eq!(request.host(), Some("forwarded.lacot.org"));
    }

    #[cfg(feature = "router")]
    #[test]
    fn rebuild_with_config_drops_a_default_port_after_lowercasing() {
        let config = RouterConfig {
            ignore_host_case: true,
            ..RouterConfig::default()
        };
        let request = Request {
            host: Some("LACOT.ORG:443".to_string()),
            ..Request::from_str("/x").unwrap()
        };

        assert_eq!(Request::rebuild_with_config(&config, &request).host(), Some("lacot.org"));
    }
}
