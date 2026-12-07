#![allow(dead_code)]
use atlassian_tests::*;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/shared.rs"));

fn jira_search_issues(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_search_issues.rs"))
}

fn jira_get_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_get_issue.rs"))
}

fn jira_create_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_create_issue.rs"))
}

fn jira_add_comment(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_add_comment.rs"))
}

fn jira_transition_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/jira_transition_issue.rs"))
}

fn site_config() {
    set_config(json!({ "base_url": "https://acme.atlassian.net" }));
}

fn page(n: usize) -> Sent {
    requests()[n].clone()
}

#[test]
fn searches_issues_with_jql_and_a_clamped_limit() {
    site_config();
    reply(200, "{\"issues\":[]}");

    let result = jira_search_issues(
        json!({ "jql": "project = ABC AND status = 'In Progress'", "max_results": 500 }),
    )
    .unwrap();

    assert_eq!(result, "HTTP 200\n{\"issues\":[]}");
    assert_eq!(
        page(0).url,
        "https://acme.atlassian.net/rest/api/3/search/jql?jql=project%20%3D%20ABC%20AND%20status%20%3D%20%27In%20Progress%27&maxResults=50&fields=summary%2Cstatus%2Cassignee"
    );
    assert_eq!(page(0).method, "GET");
}

#[test]
fn gets_an_issue_and_refuses_keys_that_could_leave_the_path() {
    site_config();
    reply(200, "{\"key\":\"ABC-123\"}");

    let found = jira_get_issue(json!({ "issue_key": "ABC-123" })).unwrap();
    let escaped = jira_get_issue(json!({ "issue_key": "../../x" })).unwrap();
    let invalid = jira_get_issue(json!({ "issue_key": "ABC-1/../2" })).unwrap();

    assert_eq!(found, "HTTP 200\n{\"key\":\"ABC-123\"}");
    assert_eq!(escaped, "Invalid issue_key: ../../x");
    assert_eq!(invalid, "Invalid issue_key: ABC-1/../2");
    assert_eq!(requests().len(), 1);
}

#[test]
fn creates_an_issue_with_the_description_as_adf() {
    site_config();
    reply(201, "{\"key\":\"ABC-9\"}");

    let result = jira_create_issue(json!({ "project_key": "ABC", "issue_type": "Bug",
        "summary": "Crash", "description": "line one\n\nline three" }))
    .unwrap();

    assert_eq!(result, "HTTP 201\n{\"key\":\"ABC-9\"}");
    assert_eq!(page(0).method, "POST");
    assert_eq!(page(0).url, "https://acme.atlassian.net/rest/api/3/issue");
    assert_eq!(
        page(0).json(),
        json!({ "fields": {
            "project": { "key": "ABC" },
            "issuetype": { "name": "Bug" },
            "summary": "Crash",
            "description": { "type": "doc", "version": 1, "content": [
                { "type": "paragraph", "content": [{ "type": "text", "text": "line one" }] },
                { "type": "paragraph" },
                { "type": "paragraph", "content": [{ "type": "text", "text": "line three" }] }
            ] }
        } })
    );
}

#[test]
fn adds_a_comment_as_adf_and_a_bad_key_sends_nothing() {
    site_config();
    reply(201, "{}");

    let result = jira_add_comment(json!({ "issue_key": "ABC-1", "comment": "Done\r\n" })).unwrap();
    let invalid = jira_add_comment(json!({ "issue_key": "x y", "comment": "c" })).unwrap();

    assert_eq!(result, "HTTP 201\n{}");
    assert_eq!(invalid, "Invalid issue_key: x y");
    assert_eq!(requests().len(), 1);
    assert_eq!(page(0).url, "https://acme.atlassian.net/rest/api/3/issue/ABC-1/comment");
    assert_eq!(
        page(0).json(),
        json!({ "body": { "type": "doc", "version": 1, "content": [
            { "type": "paragraph", "content": [{ "type": "text", "text": "Done" }] },
            { "type": "paragraph" }
        ] } })
    );
}

const TRANSITIONS: &str = "{\"transitions\":[{\"id\":\"11\",\"name\":\"Start\",\"to\":{\"name\":\"In Progress\"}},{\"id\":\"31\",\"name\":\"Finish\",\"to\":{\"name\":\"Done\"}}]}";

#[test]
fn moves_an_issue_by_transition_name_or_target_status_ignoring_case() {
    site_config();
    for wanted in ["done", "FINISH"] {
        reply(200, TRANSITIONS);
        reply(204, "");
        let result = jira_transition_issue(json!({ "issue_key": "ABC-1", "status_name": wanted })).unwrap();
        assert_eq!(result, "HTTP 204\n");
    }

    let sent = requests();
    assert_eq!(sent.len(), 4);
    assert_eq!(sent[0].method, "GET");
    assert_eq!(sent[0].url, "https://acme.atlassian.net/rest/api/3/issue/ABC-1/transitions");
    assert_eq!(sent[1].method, "POST");
    assert_eq!(sent[1].json(), json!({ "transition": { "id": "31" } }));
    assert_eq!(sent[3].json(), json!({ "transition": { "id": "31" } }));
}

#[test]
fn lists_the_available_transitions_when_none_matches() {
    site_config();
    reply(200, TRANSITIONS);

    let result = jira_transition_issue(json!({ "issue_key": "ABC-1", "status_name": "Closed" })).unwrap();

    assert_eq!(result, "No transition to 'Closed'. Available: Start, Finish");
    assert_eq!(requests().len(), 1);
}

#[test]
fn a_failed_transition_lookup_is_returned_as_it_is() {
    site_config();
    reply(403, "forbidden");

    let result = jira_transition_issue(json!({ "issue_key": "ABC-1", "status_name": "Done" })).unwrap();

    assert_eq!(result, "HTTP 403\nforbidden");
    assert_eq!(requests().len(), 1);
}

#[test]
fn missing_arguments_are_an_error_that_names_the_field() {
    site_config();
    let error = jira_get_issue(json!({})).unwrap_err();
    assert!(error.contains("issue_key"), "{error}");
    assert!(requests().is_empty());
}
