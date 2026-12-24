use crate::{SnusbaseServer, snusbase::SnusbaseClient};
use rmcp::{
    RoleClient, ServiceExt,
    model::{CallToolRequestParams, CallToolResult},
    service::RunningService,
};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path},
};

/// Connects an MCP client to a server whose Snusbase API is `api`.
async fn connect(api: &MockServer) -> RunningService<RoleClient, ()> {
    let client = SnusbaseClient::with_base_url("sb_test".into(), api.uri()).unwrap();
    let (server_io, client_io) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let service = SnusbaseServer::new(client).serve(server_io).await.unwrap();
        service.waiting().await.unwrap();
    });
    ().serve(client_io).await.unwrap()
}

async fn call(api: &MockServer, tool: &'static str, arguments: Value) -> CallToolResult {
    let params =
        CallToolRequestParams::new(tool).with_arguments(arguments.as_object().unwrap().clone());
    connect(api).await.call_tool(params).await.unwrap()
}

fn error_text(result: &CallToolResult) -> &str {
    assert_eq!(result.is_error, Some(true));
    &result.content[0].as_text().unwrap().text
}

#[tokio::test]
async fn lists_the_four_tools() {
    let api = MockServer::start().await;
    let tools = connect(&api).await.list_all_tools().await.unwrap();

    let names: Vec<_> = tools.iter().map(|t| t.name.as_ref()).collect();
    assert_eq!(
        names,
        [
            "snusbase_hash_lookup",
            "snusbase_ip_whois",
            "snusbase_search",
            "snusbase_stats"
        ]
    );
    for tool in &tools {
        assert_eq!(
            tool.annotations.as_ref().unwrap().read_only_hint,
            Some(true)
        );
    }

    let search = Value::Object((*tools[2].input_schema).clone());
    assert_eq!(search["required"], json!(["terms", "types"]));
    assert_eq!(
        search["properties"]["types"]["items"]["enum"],
        json!([
            "email", "username", "password", "hash", "name", "lastip", "_domain"
        ])
    );
}

#[tokio::test]
async fn search_forwards_parameters_and_returns_structured_content() {
    let api = MockServer::start().await;
    let response = json!({
        "took": 1.5,
        "size": 1,
        "results": {"DB": [{"email": "a@example.com", "uid": 7}]}
    });
    Mock::given(method("POST"))
        .and(path("/data/search"))
        .and(header("Auth", "sb_test"))
        .and(body_json(json!({
            "terms": ["example.com"],
            "types": ["_domain", "lastip"],
            "wildcard": true,
            "group_by": false
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(&response))
        .mount(&api)
        .await;

    let result = call(
        &api,
        "snusbase_search",
        json!({"terms": ["example.com"], "types": ["_domain", "lastip"], "wildcard": true, "group_by": false}),
    )
    .await;

    assert_eq!(result.structured_content, Some(response));
    assert_eq!(result.is_error, Some(false));
}

#[tokio::test]
async fn stats_and_whois_accept_the_documented_response_shapes() {
    let api = MockServer::start().await;
    let stats = json!({
        "rows": 10,
        "tables": {"DB": ["email"]},
        "features": {"hash_lookup": []}
    });
    let whois = json!({
        "took": 57,
        "size": 1,
        "results": {"12.34.56.78": {"country": "United States"}},
        "errors": {"127.0.0.1": "reserved range"}
    });
    Mock::given(method("GET"))
        .and(path("/data/stats"))
        .and(header("Auth", "sb_test"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&stats))
        .mount(&api)
        .await;
    Mock::given(method("POST"))
        .and(path("/tools/ip-whois"))
        .and(body_json(json!({"terms": ["12.34.56.78", "127.0.0.1"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(&whois))
        .mount(&api)
        .await;

    let result = call(&api, "snusbase_stats", json!({})).await;
    assert_eq!(result.structured_content, Some(stats));

    let result = call(
        &api,
        "snusbase_ip_whois",
        json!({"terms": ["12.34.56.78", "127.0.0.1"]}),
    )
    .await;
    assert_eq!(result.structured_content, Some(whois));
}

#[tokio::test]
async fn hash_lookup_defaults_to_the_hash_type() {
    let api = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/tools/hash-lookup"))
        .and(body_json(json!({"terms": ["abc"], "types": ["hash"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"size": 0})))
        .mount(&api)
        .await;

    let result = call(&api, "snusbase_hash_lookup", json!({"terms": ["abc"]})).await;
    assert_eq!(result.structured_content, Some(json!({"size": 0})));
}

#[tokio::test]
async fn api_failures_are_visible_tool_errors() {
    let api = MockServer::start().await;
    Mock::given(path("/data/stats"))
        .respond_with(
            ResponseTemplate::new(401).set_body_json(json!({"errors": ["Invalid API key"]})),
        )
        .mount(&api)
        .await;
    Mock::given(path("/tools/ip-whois"))
        .respond_with(ResponseTemplate::new(429).insert_header("X-Rate-Limit-Reset", "42"))
        .mount(&api)
        .await;

    let result = call(&api, "snusbase_stats", json!({})).await;
    let text = error_text(&result);
    assert!(
        text.contains("401") && text.contains("Invalid API key"),
        "{text}"
    );

    let result = call(&api, "snusbase_ip_whois", json!({"terms": ["1.1.1.1"]})).await;
    let text = error_text(&result);
    assert!(text.contains("resets in 42 seconds"), "{text}");
}
