//! The helpers in src/shared.rs: the API root from config, UTC text, base64.
#![allow(dead_code)]
use github_tests::*;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/shared.rs"));

fn github_read_file(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_read_file.rs"))
}

fn github_list_directory(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_list_directory.rs"))
}

fn github_create_branch(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_create_branch.rs"))
}

fn github_commit_files(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_commit_files.rs"))
}

fn github_create_pull_request(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_create_pull_request.rs"))
}

fn github_get_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_get_issue.rs"))
}

fn github_search_issues(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_search_issues.rs"))
}

fn github_create_issue(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_create_issue.rs"))
}

fn github_add_comment(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/github_add_comment.rs"))
}

#[test]
fn the_api_root_defaults_to_github_and_follows_the_config() {
    set_config(json!({}));
    assert_eq!(api_base().unwrap(), "https://api.github.com");
    set_config(json!({ "base_url": "https://ghe.example.com/api/v3/?x=1" }));
    assert_eq!(api_base().unwrap(), "https://ghe.example.com/api/v3");
    reply(200, "{\"title\":\"t\",\"state\":\"open\"}");
    github_get_issue(json!({ "owner": "a", "repo": "b", "number": 1 })).unwrap();
    assert_eq!(requests()[0].url, "https://ghe.example.com/api/v3/repos/a/b/issues/1");
}

#[test]
fn an_unusable_base_url_is_an_error_before_any_request() {
    for bad in ["not a url", "ftp://api.github.com", "https://", "https://me:pw@api.github.com"] {
        set_config(json!({ "base_url": bad }));
        let error = github_get_issue(json!({ "owner": "a", "repo": "b", "number": 1 })).unwrap_err();
        assert!(error.starts_with("invalid GitHub base URL"), "{bad}: {error}");
    }
    assert!(requests().is_empty());
}

#[test]
fn utc_formats_unix_times() {
    assert_eq!(utc(0), "1970-01-01 00:00:00 UTC");
    assert_eq!(utc(1_700_000_000), "2023-11-14 22:13:20 UTC");
    assert_eq!(utc(1_709_164_800), "2024-02-29 00:00:00 UTC");
}

#[test]
fn base64_decodes_padding_and_line_breaks_and_rejects_garbage() {
    assert_eq!(base64_decode("aGk=").unwrap(), b"hi");
    assert_eq!(base64_decode("aGVs\nbG8=\n").unwrap(), b"hello");
    assert_eq!(base64_decode("").unwrap(), b"");
    assert!(base64_decode("a$b=").is_none());
    assert!(base64_decode("aGk=aGk").is_none());
}

#[test]
fn ref_and_path_checks() {
    assert!(ref_name("ref", "feature/x-1.2_y").is_ok());
    for bad in ["", "a..b", "/a", "a/", "a//b", "-x", "a b", "a~1", "x.lock", "a:b"] {
        assert!(ref_name("ref", bad).is_err(), "{bad}");
    }
    assert_eq!(repo_file("path", "/a/b.txt/").unwrap(), "a/b.txt");
    for bad in ["", "/", "a/../b", "./a", "a\\b", ".GIT/x", "a//b"] {
        assert!(repo_file("path", bad).is_err(), "{bad}");
    }
    assert_eq!(encode_path("a b/ä.txt"), "a%20b/%C3%A4.txt");
}
