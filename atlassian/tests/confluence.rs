#![allow(dead_code)]
use atlassian_tests::*;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/shared.rs"));

fn confluence_search_pages(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/confluence_search_pages.rs"))
}

fn confluence_get_page(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/confluence_get_page.rs"))
}

fn confluence_create_page(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/confluence_create_page.rs"))
}

fn confluence_update_page(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/confluence_update_page.rs"))
}

fn site_config() {
    set_config(json!({ "base_url": "https://acme.atlassian.net" }));
}

#[test]
fn searches_pages_with_cql_and_a_clamped_limit() {
    site_config();
    reply(200, "{\"results\":[]}");

    let result = confluence_search_pages(
        json!({ "cql": "type = page AND text ~ \"onboarding\"", "limit": 0 }),
    )
    .unwrap();

    assert_eq!(result, "HTTP 200\n{\"results\":[]}");
    assert_eq!(
        requests()[0].url,
        format!(
            "https://acme.atlassian.net/wiki/rest/api/search?cql={}&limit=1",
            url_encode("type = page AND text ~ \"onboarding\"")
        )
    );
}

#[test]
fn gets_a_page_in_storage_format_and_refuses_ids_that_are_not_numbers() {
    site_config();
    reply(200, "{\"id\":\"12345\"}");

    let found = confluence_get_page(json!({ "page_id": "12345" })).unwrap();
    let invalid = confluence_get_page(json!({ "page_id": "1/../2" })).unwrap();

    assert_eq!(found, "HTTP 200\n{\"id\":\"12345\"}");
    assert_eq!(invalid, "Invalid page_id: 1/../2");
    assert_eq!(requests().len(), 1);
    assert_eq!(
        requests()[0].url,
        "https://acme.atlassian.net/wiki/api/v2/pages/12345?body-format=storage"
    );
}

#[test]
fn creates_a_page_in_the_space_found_by_its_key_below_a_parent() {
    site_config();
    reply(200, "{\"results\":[{\"id\":\"777\"}]}");
    reply(200, "{\"id\":\"1\"}");

    let result = confluence_create_page(
        json!({ "space_key": "TEAM", "title": "Notes", "body": "<p>Hi</p>", "parent_id": "42" }),
    )
    .unwrap();

    assert_eq!(result, "HTTP 200\n{\"id\":\"1\"}");
    let sent = requests();
    assert_eq!(sent[0].url, "https://acme.atlassian.net/wiki/api/v2/spaces?keys=TEAM");
    assert_eq!(sent[1].method, "POST");
    assert_eq!(sent[1].url, "https://acme.atlassian.net/wiki/api/v2/pages");
    assert_eq!(
        sent[1].json(),
        json!({
            "spaceId": "777", "status": "current", "title": "Notes", "parentId": "42",
            "body": { "representation": "storage", "value": "<p>Hi</p>" }
        })
    );
}

#[test]
fn an_empty_parent_creates_a_top_level_page() {
    site_config();
    reply(200, "{\"results\":[{\"id\":\"777\"}]}");
    reply(200, "{}");

    let result = confluence_create_page(
        json!({ "space_key": "TEAM", "title": "Top", "body": "", "parent_id": " " }),
    )
    .unwrap();

    assert_eq!(result, "HTTP 200\n{}");
    assert_eq!(
        requests()[1].json(),
        json!({
            "spaceId": "777", "status": "current", "title": "Top",
            "body": { "representation": "storage", "value": "" }
        })
    );
}

#[test]
fn names_an_unknown_space_and_returns_failed_lookups_as_they_are() {
    site_config();
    let args = |key: &str| json!({ "space_key": key, "title": "t", "body": "b", "parent_id": "" });
    reply(200, "{\"results\":[]}");
    reply(401, "no");

    let unknown = confluence_create_page(args("NOPE")).unwrap();
    let denied = confluence_create_page(args("DENIED")).unwrap();

    assert_eq!(unknown, "Space 'NOPE' not found");
    assert_eq!(denied, "HTTP 401\nno");
    assert!(requests().iter().all(|sent| sent.method == "GET"));
}

#[test]
fn updates_a_page_with_the_next_version_number() {
    site_config();
    reply(200, "{\"id\":\"42\",\"version\":{\"number\":6}}");
    reply(200, "{\"ok\":true}");

    let result = confluence_update_page(json!({ "page_id": "42", "title": "New", "body": "<p>x</p>" })).unwrap();
    let invalid = confluence_update_page(json!({ "page_id": "4 2", "title": "t", "body": "b" })).unwrap();

    assert_eq!(result, "HTTP 200\n{\"ok\":true}");
    assert_eq!(invalid, "Invalid page_id: 4 2");
    let sent = requests();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1].method, "PUT");
    assert_eq!(sent[1].url, "https://acme.atlassian.net/wiki/api/v2/pages/42");
    assert_eq!(
        sent[1].json(),
        json!({
            "id": "42", "status": "current", "title": "New",
            "body": { "representation": "storage", "value": "<p>x</p>" },
            "version": { "number": 7 }
        })
    );
}

#[test]
fn a_page_without_a_version_number_is_an_error() {
    site_config();
    reply(200, "{\"id\":\"42\"}");
    let error = confluence_update_page(json!({ "page_id": "42", "title": "t", "body": "b" })).unwrap_err();
    assert!(error.contains("version"), "{error}");
}

#[test]
fn a_failed_read_before_an_update_is_returned_and_nothing_is_written() {
    site_config();
    reply(404, "missing");

    let result = confluence_update_page(json!({ "page_id": "42", "title": "t", "body": "b" })).unwrap();

    assert_eq!(result, "HTTP 404\nmissing");
    assert_eq!(requests().len(), 1);
}
