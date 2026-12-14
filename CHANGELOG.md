## Unreleased

* [api] Add `client_typology` to `Example`: the score of each client typology of the request, on 0..=255, for an example to be tested against the rules on the client typology
* [router] Add the `client_typology` rule trigger (`source.client_typology`): the rule only matches a request whose score for a client typology, on 0..=255, is strictly greater (`greater_than`) or lower (`lower_than`) than a threshold; the scores are read from the enrichment of the request (`Request::enrichment`), and the trace tells which constraint held (`client_typology_group`); a rule test gives them with `client_typology` - without them, or with a constraint this version does not know, the rule never matches
* [http] Add `peer_addr` to `Request`: the address of the connection, before the trusted proxies are peeled off, as given to `redirectionio_request_set_forwarded()`
* [api] Add `enrichment` to `Request`, `Action` and `Log`: what the agent learns of a request when matching it - for now its client typology - given back with the action, so that the log of the request carries it (`Log::with_enrichment()`, and from the action given to `redirectionio_api_create_log_in_json()` or the wasm `create_log_in_json()`); a module that does not know it ignores it
* [wasm] The JavaScript dependencies (`wasm-bindgen`, `wasm-tracing`, `chrono/wasmbind`, `getrandom/wasm_js`) are only pulled by the `wasmbind` feature, so that the library runs in a non-JS wasm runtime - such an embedder provides its own randomness source, for instance getrandom's `custom` backend; `web-sys` is no longer a dependency
* [ffi] Add `redirectionio_trusted_proxies_contains()`, which tells whether an address is one of the trusted proxies
* [http] Add `fingerprints` to `Request` and `Log`: the `tls` (JA4), `tcp` (p0f signature) and `http2` (Akamai format) fingerprints of the client connection, set with `Request::set_fingerprint()`, `redirectionio_request_set_fingerprint()` or the wasm `Request.set_fingerprint()` by the integration which can read them - an unknown name, an empty value, or one longer than 256 bytes or not printable ASCII is ignored
* [api] Add `client_ip` to `Log`: the request remote address, as resolved from the trusted proxies by `redirectionio_request_set_forwarded()` or `Request::set_remote_ip()`
* [api] Add a selection of the request headers to `Log` (`Accept`, `Accept-Language`, `Accept-Encoding`, `From`, `Sec-Fetch-*`, `Sec-CH-UA*`), lowercased and cut at 256 bytes, along with `Signature`, `Signature-Input` and `Signature-Agent` (RFC 9421), kept whole up to 1024 bytes and left out beyond - no other header is logged; the list is always sent by `Log::from_proxy()`, even empty
* [action] Add the `captcha` rule action: without a valid cookie (`rio_captcha` unless `cookie_name` says otherwise, any name that is not a plain token falling back to it), the request is answered with a 403 HTML page running a proof of work and browser automation checks, which then stores its result in the cookie; the cookie is checked statelessly (HMAC keyed by the new `RouterConfig::captcha_secret`, so that a browser that solved a challenge goes through every captcha rule of the router, and bound to the client network and user agent, expiry, proof of work; no secret, no challenge), the rule stops the processing while the challenge is served, and the outcome is logged as a `captcha:challenged`, `captcha:rejected` or `captcha:passed` tag - ignored on a rule with a response status codes trigger, and on an unknown provider
* [router] `ignore_header_case` no longer lowercases the header values of the request: `Request::rebuild_with_config()`, `Request::from_example()` and `redirectionio_request_create()` keep them as received, and the header triggers ignore their case when comparing - a `request_header` variable or a header marker now keeps the case of the value, and the captcha cookie can be checked

## 3.4.0 - 05-10-2026

* [http] Drop a default port (80 or 443) from the request host, whatever the scheme, in every `Request` constructor, `set_host()` and `rebuild_with_config()`: a rule on `example.com` now matches a client sending `Host: example.com:443`, any other port is kept
* [http] Add `Request::set_scheme()` and `Request::set_host()`
* [ffi] Add `redirectionio_request_set_forwarded()`, which also takes the scheme and the host from a trusted proxy's `Forwarded` header - `redirectionio_request_set_remote_addr()` still only sets the remote ip
* [action] Add the `log_tags` rule action: tags from every applied rule are merged, deduplicated and sorted by `Action::get_log_tags()`, honouring the rule's response status codes trigger
* [api] Add `tags` to `Log`, set with `Log::with_tags()` - the FFI and wasm `create_log_in_json` fill it from the action
* [router] Add the `response_header` variable, resolved from the backend response headers before the header filters apply: usable in header filters, body filters and log tags, so a rule can tag the logs with a response header then remove it
* [action] Add the `request_header_filters` rule action, which adds, replaces or removes headers of the request forwarded to the backend with `Action::filter_request_headers()`; framing and hop-by-hop headers (`Host`, `Content-Length`, `Connection`…) are never changed, and the action is ignored on a rule with a response status codes trigger - a `response_header` variable falls back to its default there
* [ffi] Add `redirectionio_action_request_header_filter_filter()`, which returns null when the request has to be left untouched; non UTF-8 request headers are forwarded untouched
* [api] Add `backend_request_headers` to the explain request and test examples output
* [api] Report a backend switch as applied when replaying a test example
* [chore] Update dependencies (lol_html 3, html-to-markdown-rs 3.11…)

## 3.3.0 - 29-07-2026

* [filter] Do not append or prepend text to media and other binary content types, which splicing corrupts - replacing a body still applies to every content type
* [action] Expose the agent protocol version carried in match responses: `PROTOCOL_VERSION_MAJOR`/`PROTOCOL_VERSION_MINOR`, `Action::set_agent_protocol_version()` and `Action::agent_supports_rule_count()`, so a proxy can tell whether the agent understands the `RULE_COUNT` command (protocol >= 1.1) before sending it
* [ffi] Add `redirectionio_action_agent_supports_rule_count()`
* [router] Fix options for variables with output transforms
* [router] Fix rule matching for sampling, and ignore sampling in examples

## 3.2.0 - 26-06-2026

* [action] Fix capture backend response headers to pass them to body filters before redirection.io mutates them

## 3.1.1 - 03-06-2026

* [chore] Avoid string memory allocation in some cases to improve performance
* [ffi] Add new ffi endpoint to free memory from rust side, since memory allocator may be different
* [exemple] Allow to pass headers / body when testing example

## 3.1.0 - 04-04-2026

* [action] Add new action to transform html into markdown
* [action] Add new html filters, to allow remove, or adding html after / before an element
* [ffi] remove log callback (keep the method for BC purpose, but it does not do anything), only allow to enable trace on
  stderr
* [log] replace log with tracing

## 3.0.0 - 26-02-2026

* [chore] Migrate to rust 2024 edition
* [action] Replace custom html parser with lol_html
* [action] Add support for capturing values in html
* [router] Fix header case sensitivity in header filters and actions
* [router] Make header and host matching case insensitive by default
* [log] Add support to pass match and proxy duration in log
* [router] Fix not one of ip triggers
* [router] Add cache support for regex in headers
* [action] Add support for overriding proxy destination (only in next agent version)
* [wasm] Add a method to serialize the action matched for a response
* [router] Add a config option to ignore all query parameters
* [router] Add a config option respect the order of query parameters (matching a=a&b=b against match b=b&a=a will not
  match if the option is true)
* [wasm] Add a method to check if an action will need to manipulate the response.

## 2.11.2 - 17-05-2024

* Add wasmbindgen feature to not expose the library as a javascript module when used as a dependency by default

## 2.11.1 - 17-05-2024

* Fix request time in proxy log to work with millisecond precision
* Export this library as a javascript module with webassembly

## 2.11.0 - 27-02-2024

* Fix wasm integration by removing call to `SystemTime::now` which is not available in wasm
* Fix default local network for trusted proxies
* Add default header action

## 2.10.1 - 06-02-2024

* Fix building without specific features

## 2.10.0 - 06-02-2024

* Updated dependencies
* Fix request time in log
* Add backend duration to log

## 2.9.0 - 02-10-2023

* Updated dependencies
* Improve memory usage in router
* Improve performance when creating a router
* Improve performance when using html filters

## 2.8.0 - 26-05-2023

* Fix parsing bug in ip address for logs and request matching
* Fix incorrect behavior when matching a request against a response status code
* Add support for excluding methods in request matching
* Add support for excluding response status code in request matching

## 2.7.1 - 23-03-2023

* Add optional features to libredirectionio, to allow better compilation on wasm target

## 2.7.0 - 20-03-2023

* Add new trigger support for date, time and date time

## 2.6.0 - 08-03-2023

* Add support for deflate and brotli compression
* Avoid creating a body filter if there is only compression and no real filters
* Fix supporting host with port
* Add support to trusted proxies in log to avoid collecting their ips
* Support streaming body when there is compression

## 2.5.2 - 24-11-2022

* Fix a bug in wasm target compilation that make it impossible to compile

## 2.5.1 - 23-11-2022

* Ensure order for rules, no rules will always be applied in the same order even if they have the same priority, as they
  are sorted by their ID
* Body filters will now only be applied on a correct content-type header

## 2.5.0 - 28-10-2022

* Add support for gzip compression in body filter
* Hardened error handling in body filter

## 2.4.0 - 07-07-2022

* Update crate to publish on crates.io

## 2.3.0 - 13-04-2022

* Add support to trigger on specific ip address
* Add variable feature which allow using request properties in action values
* Add append/prepend/replace text content
* Fix cases when an url could not be parsed
* Fix wrong rule ids reported in log or header

## 2.2.0 - 21-04-2021

* Add cache support for cloudflare worker

## 2.1.1 - 16-03-2021

* Dependencies update

## 2.1.0 - 02-02-2021

* Allow to globally ignore and copy specific query parameter
* Add client ip to log
* Extract ip from forwraded header in log

## 2.0.0 - 11-01-2021

* Initial stable version of libredirectionio
