//! The helpers in src/shared.rs: the site, errors, ADF, key checks.
#![allow(dead_code)]
use atlassian_tests::*;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/shared.rs"));

fn jira_get_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_get_issue.rs"))
}

fn site_config() {
    set_config(json!({ "base_url": "https://acme.atlassian.net" }));
}

#[test]
fn the_base_url_is_reduced_to_scheme_and_host() {
    set_config(json!({ "base_url": "https://example.atlassian.net/wiki/spaces/X" }));
    assert_eq!(site().unwrap(), "https://example.atlassian.net");
    set_config(json!({ "base_url": "http://127.0.0.1:8080/x?y=1" }));
    assert_eq!(site().unwrap(), "http://127.0.0.1:8080");
}

#[test]
fn an_unusable_base_url_is_an_error_before_any_request() {
    for bad in ["not a url", "ftp://x.atlassian.net", "https://", "https://me:pw@x.atlassian.net"] {
        set_config(json!({ "base_url": bad }));
        let error = jira_get_issue(json!({ "issue_key": "ABC-1" })).unwrap_err();
        assert!(error.starts_with("invalid Atlassian base URL"), "{bad}: {error}");
    }
    set_config(json!({}));
    assert_eq!(
        jira_get_issue(json!({ "issue_key": "ABC-1" })).unwrap_err(),
        "config.base_url is not set"
    );
    assert!(requests().is_empty());
}

#[test]
fn returns_the_status_and_body_also_for_errors() {
    site_config();
    reply(404, "{\"errorMessages\":[\"gone\"]}");

    let result = jira_get_issue(json!({ "issue_key": "ABC-1" })).unwrap();

    assert_eq!(result, "HTTP 404\n{\"errorMessages\":[\"gone\"]}");
    let sent = &requests()[0];
    assert_eq!(sent.method, "GET");
    assert_eq!(sent.url, "https://acme.atlassian.net/rest/api/3/issue/ABC-1");
}

#[test]
fn the_tool_sets_no_credentials_the_host_adds_them() {
    site_config();
    reply(200, "{}");
    jira_get_issue(json!({ "issue_key": "ABC-1" })).unwrap();
    let headers = &requests()[0].headers;
    assert!(headers.iter().all(|(name, _)| !name.eq_ignore_ascii_case("authorization")), "{headers:?}");
}

#[test]
fn a_network_failure_is_an_error_for_the_model() {
    site_config();
    fail("connection refused");

    let error = jira_get_issue(json!({ "issue_key": "ABC-1" })).unwrap_err();

    assert_eq!(error, "request to https://acme.atlassian.net failed: connection refused");
}

#[test]
fn issue_keys_and_page_ids_are_checked_against_their_patterns() {
    for ok in ["ABC-1", "a_b2-34", "10001", "X-0"] {
        assert!(is_issue_key(ok), "{ok}");
    }
    for bad in ["", "-1", "1ABC-2", "ABC-", "ABC-1/../2", "../../x", "x y", "AB-C", "ABC-1-2"] {
        assert!(!is_issue_key(bad), "{bad}");
    }
    assert!(is_page_id("12345") && !is_page_id("") && !is_page_id("1/../2") && !is_page_id("4 2"));
}

#[test]
fn adf_has_one_paragraph_per_line_and_empty_paragraphs_for_blank_lines() {
    let text = |line: &str| json!({ "type": "paragraph", "content": [{ "type": "text", "text": line }] });
    let empty = json!({ "type": "paragraph" });
    assert_eq!(adf_document("a\r\nb\rc\n\nd")["content"], json!([text("a"), text("b"), text("c"), empty, text("d")]));
    assert_eq!(adf_document("")["content"], json!([empty]));
    assert_eq!(adf_document("Done\r\n")["content"], json!([text("Done"), empty]));
}

#[test]
fn url_encode_escapes_everything_but_unreserved_characters() {
    assert_eq!(url_encode("a b&c=d~é"), "a%20b%26c%3Dd~%C3%A9");
}
