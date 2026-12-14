use serde::{Deserialize, Serialize};

use crate::http::{Addr, Enrichment, Fingerprints, Header, Request};

/// The only request headers a log carries: cookies and credentials travel in headers too.
const LOGGED_HEADERS: [&str; 4] = ["accept", "accept-language", "accept-encoding", "from"];
const LOGGED_HEADER_PREFIXES: [&str; 2] = ["sec-fetch-", "sec-ch-ua"];
const LOGGED_HEADER_MAX_LENGTH: usize = 256;
/// HTTP Message Signatures (RFC 9421) cannot be verified once cut: one too long is left out.
const SIGNATURE_HEADERS: [&str; 3] = ["signature", "signature-input", "signature-agent"];
const SIGNATURE_HEADER_MAX_LENGTH: usize = 1024;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Log {
    code: u16,
    to: String,
    time: u128,
    proxy: String,
    ips: Option<Vec<String>>,
    /// The client address once the trusted proxies are peeled off, unlike `ips` which also holds
    /// whatever the client wrote in its forwarding headers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_ip: Option<String>,
    from: FromLog,
    duration: Option<u128>,
    match_duration: Option<u128>,
    proxy_duration: Option<u128>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    enrichment: Option<Enrichment>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct FromLog {
    #[serde(rename = "ruleIds")]
    rule_ids: Option<Vec<String>>,
    url: String,
    method: Option<String>,
    scheme: Option<String>,
    host: Option<String>,
    referer: Option<String>,
    #[serde(rename = "userAgent")]
    user_agent: Option<String>,
    #[serde(rename = "contentType")]
    content_type: Option<String>,
    /// Always sent by `from_proxy`, even empty, so that a request carrying none of the logged
    /// headers is not mistaken for a log written by an integration that does not send them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    headers: Option<Vec<Header>>,
    #[serde(default, skip_serializing_if = "Fingerprints::is_empty")]
    fingerprints: Fingerprints,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LegacyLog {
    status_code: u16,
    host: Option<String>,
    method: Option<String>,
    request_uri: Option<String>,
    user_agent: Option<String>,
    referer: Option<String>,
    scheme: Option<String>,
    use_json: Option<bool>,
    target: Option<String>,
    rule_id: Option<String>,
}

impl Log {
    pub fn from_legacy(legacy: LegacyLog, proxy: String) -> Self {
        let now = chrono::Utc::now().timestamp() as u128;

        Log {
            code: legacy.status_code,
            to: legacy.target.unwrap_or_default(),
            time: now,
            proxy,
            ips: None,
            client_ip: None,
            from: FromLog {
                rule_ids: legacy.rule_id.map(|id| vec![id]),
                url: legacy.request_uri.unwrap_or_default(),
                method: legacy.method,
                scheme: legacy.scheme,
                host: legacy.host,
                referer: legacy.referer,
                user_agent: legacy.user_agent,
                content_type: None,
                headers: None,
                fingerprints: Fingerprints::default(),
            },
            duration: None,
            match_duration: None,
            proxy_duration: None,
            tags: Vec::new(),
            enrichment: None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn from_proxy(
        request: &Request,
        code: u16,
        response_headers: &[Header],
        rule_ids: Vec<String>,
        proxy: &str,
        request_start_time: u128,
        action_match_time: u128,
        proxy_response_time: Option<u128>,
        client_ip: &str,
    ) -> Log {
        let mut location = None;
        let mut user_agent = None;
        let mut referer = None;
        let mut content_type = None;
        let mut headers = Vec::new();
        let mut ips = Vec::new();
        let now = chrono::Utc::now().timestamp_millis() as u128;
        let duration = now.checked_sub(request_start_time);
        let match_duration = action_match_time.checked_sub(request_start_time);
        let proxy_duration = proxy_response_time.and_then(|ms| ms.checked_sub(action_match_time));

        if let Ok(addr) = client_ip.parse::<Addr>() {
            ips.push(addr.addr);
        }

        for header in &request.headers {
            if let Some(logged) = logged_header(header) {
                headers.push(logged);
            }

            if header.name.to_lowercase() == "user-agent" {
                user_agent = Some(header.value.clone())
            }

            if header.name.to_lowercase() == "referer" {
                referer = Some(header.value.clone())
            }

            if header.name.to_lowercase() == "x-forwarded-for" {
                let forwarded_ips = header.value.split(',');

                for forwarded_ip in forwarded_ips {
                    if let Ok(addr) = forwarded_ip.parse::<Addr>() {
                        ips.push(addr.addr);
                    }
                }
            }

            if header.name.to_lowercase() == "forwarded" {
                for (name, val) in header.value.split(';').flat_map(|val| val.split(',')).flat_map(|pair| {
                    let mut items = pair.trim().splitn(2, '=');
                    Some((items.next()?, items.next()?))
                }) {
                    if name.trim().to_lowercase().as_str() == "for" {
                        let ip = val.trim().trim_start_matches('"').trim_end_matches('"').to_string();

                        if let Ok(ip) = ip.parse::<Addr>() {
                            ips.push(ip.addr);
                        }
                    }
                }
            }
        }

        for header in response_headers {
            if header.name.to_lowercase() == "location" {
                location = Some(header.value.clone())
            }

            if header.name.to_lowercase() == "content-type" {
                content_type = Some(header.value.clone())
            }
        }

        let from = FromLog {
            rule_ids: Some(rule_ids),
            url: request.path_and_query_skipped.original.clone(),
            method: request.method.clone(),
            scheme: request.scheme.clone(),
            host: request.host.clone(),
            referer,
            user_agent,
            content_type,
            headers: Some(headers),
            fingerprints: request.fingerprints.clone(),
        };

        Log {
            code,
            from,
            proxy: proxy.to_string(),
            time: request_start_time,
            ips: Some(ips.iter().map(|ip| ip.to_string()).collect()),
            client_ip: request.remote_addr.map(|ip| ip.to_string()),
            to: location.unwrap_or_default(),
            duration,
            match_duration,
            proxy_duration,
            tags: Vec::new(),
            enrichment: None,
        }
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn with_enrichment(mut self, enrichment: Option<Enrichment>) -> Self {
        self.enrichment = enrichment;
        self
    }

    pub fn enrichment(&self) -> Option<&Enrichment> {
        self.enrichment.as_ref()
    }
}

fn logged_header(header: &Header) -> Option<Header> {
    let name = header.name.to_ascii_lowercase();

    if SIGNATURE_HEADERS.contains(&name.as_str()) {
        return (header.value.len() <= SIGNATURE_HEADER_MAX_LENGTH).then(|| Header {
            name,
            value: header.value.clone(),
        });
    }

    if !LOGGED_HEADERS.contains(&name.as_str()) && !LOGGED_HEADER_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) {
        return None;
    }

    let mut end = header.value.len().min(LOGGED_HEADER_MAX_LENGTH);

    while !header.value.is_char_boundary(end) {
        end -= 1;
    }

    Some(Header {
        name,
        value: header.value[..end].to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::{LOGGED_HEADER_MAX_LENGTH, LegacyLog, Log, SIGNATURE_HEADER_MAX_LENGTH};
    use crate::http::{PathAndQueryWithSkipped, Request};

    fn legacy_log() -> LegacyLog {
        serde_json::from_str(r#"{"status_code":200,"host":null,"method":null,"request_uri":"/","user_agent":null,"referer":null,"scheme":null,"use_json":null,"target":null,"rule_id":null}"#).unwrap()
    }

    #[test]
    fn tags_are_omitted_when_empty() {
        let log = Log::from_legacy(legacy_log(), "proxy".to_string());

        assert!(!serde_json::to_string(&log).unwrap().contains("tags"));
    }

    #[test]
    fn tags_are_serialized() {
        let log = Log::from_legacy(legacy_log(), "proxy".to_string()).with_tags(vec!["blog".to_string(), "seo".to_string()]);

        assert!(serde_json::to_string(&log).unwrap().contains(r#""tags":["blog","seo"]"#));
    }

    #[test]
    fn client_ip_is_the_trusted_remote_address_not_a_forwarded_one() {
        let mut request = Request::new(
            PathAndQueryWithSkipped::from_static("/"),
            "/".to_string(),
            None,
            None,
            None,
            Some("203.0.113.7".parse().unwrap()),
            None,
        );
        request.add_header("X-Forwarded-For".to_string(), "66.249.66.1".to_string(), false);

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "10.0.0.1");
        let json = serde_json::to_string(&log).unwrap();

        assert!(json.contains(r#""client_ip":"203.0.113.7""#));
        assert!(json.contains(r#""ips":["10.0.0.1","66.249.66.1"]"#));
    }

    #[test]
    fn client_ip_is_omitted_when_unknown() {
        let log = Log::from_legacy(legacy_log(), "proxy".to_string());

        assert!(!serde_json::to_string(&log).unwrap().contains("client_ip"));
    }

    #[test]
    fn only_the_allowed_headers_are_logged() {
        let mut request = Request::new(
            PathAndQueryWithSkipped::from_static("/"),
            "/".to_string(),
            None,
            None,
            None,
            None,
            None,
        );

        for (name, value) in [
            ("Accept", "text/html"),
            ("Sec-Fetch-Mode", "navigate"),
            ("sec-ch-ua-mobile", "?0"),
            ("Cookie", "session=secret"),
            ("Authorization", "Bearer secret"),
            ("Accept-Language", &"é".repeat(LOGGED_HEADER_MAX_LENGTH)),
        ] {
            request.add_header(name.to_string(), value.to_string(), false);
        }

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "");
        let json = serde_json::to_value(&log).unwrap();
        let headers = json["from"]["headers"].as_array().unwrap();
        let names: Vec<&str> = headers.iter().map(|header| header["name"].as_str().unwrap()).collect();

        assert_eq!(names, ["accept", "sec-fetch-mode", "sec-ch-ua-mobile", "accept-language"]);
        assert_eq!(headers[3]["value"].as_str().unwrap().len(), LOGGED_HEADER_MAX_LENGTH);
    }

    #[test]
    fn headers_are_sent_even_when_none_is_logged() {
        let request = Request::new(
            PathAndQueryWithSkipped::from_static("/"),
            "/".to_string(),
            None,
            None,
            None,
            None,
            None,
        );
        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "");

        assert!(serde_json::to_string(&log).unwrap().contains(r#""headers":[]"#));
        assert!(
            !serde_json::to_string(&Log::from_legacy(legacy_log(), "proxy".to_string()))
                .unwrap()
                .contains("headers")
        );
    }

    #[test]
    fn signature_headers_are_logged_whole_or_not_at_all() {
        let mut request = Request::new(
            PathAndQueryWithSkipped::from_static("/"),
            "/".to_string(),
            None,
            None,
            None,
            None,
            None,
        );
        let input = format!(
            "sig1=(\"@authority\" \"signature-agent\");keyid=\"{}\";tag=\"web-bot-auth\"",
            "k".repeat(300)
        );

        request.add_header("Signature-Input".to_string(), input.clone(), false);
        request.add_header("Signature-Agent".to_string(), "\"https://bot.example\"".to_string(), false);
        request.add_header("Signature".to_string(), "x".repeat(SIGNATURE_HEADER_MAX_LENGTH + 1), false);

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "");
        let json = serde_json::to_value(&log).unwrap();
        let headers = json["from"]["headers"].as_array().unwrap();

        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0]["name"], "signature-input");
        assert_eq!(headers[0]["value"].as_str().unwrap(), input);
        assert_eq!(headers[1]["name"], "signature-agent");
    }

    #[test]
    fn fingerprints_are_logged_when_known() {
        let mut request = Request::new(
            PathAndQueryWithSkipped::from_static("/"),
            "/".to_string(),
            None,
            None,
            None,
            None,
            None,
        );
        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "");

        assert!(!serde_json::to_string(&log).unwrap().contains("fingerprints"));

        request.set_fingerprint("tls", "t13d1516h2_8daaf6152771_e5627efa2ab1");

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "");
        let json = serde_json::to_value(&log).unwrap();

        assert_eq!(
            json["from"]["fingerprints"],
            serde_json::json!({"tls": "t13d1516h2_8daaf6152771_e5627efa2ab1"})
        );
    }

    fn enriched_action() -> String {
        let mut action = crate::action::Action::default();
        action.set_enrichment(Some(crate::http::Enrichment {
            client_typology: Some(crate::http::ClientTypologyEnrichment {
                version: "v1".to_string(),
                common: "hash".to_string(),
                top: Some("search_engine".to_string()),
                scores: [("search_engine".to_string(), 230)].into(),
            }),
        }));

        serde_json::to_string(&action).unwrap()
    }

    #[test]
    fn the_log_carries_the_enrichment_the_agent_gave_back() {
        let request: Request = "/page".parse().unwrap();
        let action: crate::action::Action = serde_json::from_str(&enriched_action()).unwrap();

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "").with_enrichment(action.enrichment().cloned());
        let json = serde_json::to_value(&log).unwrap();

        assert_eq!(json["enrichment"]["client_typology"]["top"], "search_engine");
        assert_eq!(json["enrichment"]["client_typology"]["scores"]["search_engine"], 230);
        assert_eq!(json["from"]["url"], "/page");
    }

    #[test]
    fn an_action_of_an_older_agent_leaves_the_log_as_it_was() {
        let request: Request = "/page".parse().unwrap();
        let action: crate::action::Action =
            serde_json::from_str(&serde_json::to_string(&crate::action::Action::default()).unwrap()).unwrap();

        let log = Log::from_proxy(&request, 200, &[], vec![], "proxy", 0, 0, None, "").with_enrichment(action.enrichment().cloned());

        assert!(action.enrichment().is_none());
        assert!(!serde_json::to_string(&log).unwrap().contains("enrichment"));
    }

    /// What an older module does with the enrichment, which it does not know.
    #[test]
    fn an_action_is_read_whatever_fields_it_does_not_know() {
        let mut action: serde_json::Value = serde_json::from_str(&enriched_action()).unwrap();
        action["enrichment"]["a_later_enrichment"] = serde_json::json!({"key": 1});
        action["a_later_field"] = serde_json::json!([1, 2]);

        let action: crate::action::Action = serde_json::from_value(action).unwrap();

        assert_eq!(
            action.enrichment().unwrap().client_typology.as_ref().unwrap().scores["search_engine"],
            230
        );
    }
}
