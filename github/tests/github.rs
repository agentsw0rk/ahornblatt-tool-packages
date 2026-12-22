//! The tools against a scripted stand-in for the host HTTP: happy paths, errors, the commit flow.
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

fn sent(n: usize) -> Sent {
    requests()[n].clone()
}

fn b64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[test]
fn reads_a_file_and_decodes_base64_with_line_breaks() {
    reply(
        200,
        &json!({ "type": "file", "encoding": "base64", "content": "aGVsbG8g\nd29ybGQK\n" }).to_string(),
    );

    let text = github_read_file(json!({ "owner": "acme", "repo": "app", "path": "/docs/read me.md/", "ref": "v1.0" })).unwrap();

    assert_eq!(text, "hello world\n");
    assert_eq!(sent(0).method, "GET");
    assert_eq!(sent(0).url, "https://api.github.com/repos/acme/app/contents/docs/read%20me.md?ref=v1.0");
}

#[test]
fn read_file_says_so_for_directories_binaries_and_large_files() {
    reply(200, "[{\"name\":\"a\"}]");
    assert_eq!(
        github_read_file(json!({ "owner": "acme", "repo": "app", "path": "src" })).unwrap_err(),
        "src is a directory; use github_list_directory"
    );
    reply(200, &json!({ "type": "file", "encoding": "base64", "content": b64(&[0xff, 0xfe, 0x00]) }).to_string());
    assert_eq!(
        github_read_file(json!({ "owner": "acme", "repo": "app", "path": "a.bin" })).unwrap(),
        "a.bin is a binary file (3 bytes), not shown"
    );
    reply(200, &json!({ "type": "file", "encoding": "none", "content": "" }).to_string());
    assert!(github_read_file(json!({ "owner": "acme", "repo": "app", "path": "big" })).unwrap_err().contains("over 1 MiB"));
}

#[test]
fn a_truncated_answer_names_max_response_bytes() {
    reply_truncated(200, "{\"type\":");
    let error = github_read_file(json!({ "owner": "acme", "repo": "app", "path": "big.txt" })).unwrap_err();
    assert!(error.contains("max_response_bytes"), "{error}");
}

#[test]
fn lists_a_directory_and_the_root() {
    reply(
        200,
        &json!([{ "name": "src", "type": "dir", "size": 0 }, { "name": "Cargo.toml", "type": "file", "size": 120 }]).to_string(),
    );
    reply(200, "[]");

    let listing = github_list_directory(json!({ "owner": "acme", "repo": "app" })).unwrap();
    let empty = github_list_directory(json!({ "owner": "acme", "repo": "app", "path": "empty", "ref": "dev" })).unwrap();

    assert_eq!(listing, "dir  src/\nfile Cargo.toml (120 bytes)");
    assert_eq!(empty, "The directory is empty");
    assert_eq!(sent(0).url, "https://api.github.com/repos/acme/app/contents");
    assert_eq!(sent(1).url, "https://api.github.com/repos/acme/app/contents/empty?ref=dev");
}

#[test]
fn creates_a_branch_from_the_head_of_the_base() {
    reply(200, "{\"object\":{\"sha\":\"abcdef1234567\"}}");
    reply(201, "{}");

    let text = github_create_branch(json!({ "owner": "acme", "repo": "app", "branch": "feature/x", "base": "main" })).unwrap();

    assert_eq!(text, "Created branch feature/x from main at abcdef1");
    assert_eq!(sent(0).url, "https://api.github.com/repos/acme/app/git/ref/heads/main");
    assert_eq!((sent(1).method.as_str(), sent(1).url.as_str()), ("POST", "https://api.github.com/repos/acme/app/git/refs"));
    assert_eq!(sent(1).json(), json!({ "ref": "refs/heads/feature/x", "sha": "abcdef1234567" }));
}

#[test]
fn a_commit_of_text_files_is_five_requests() {
    reply(200, "{\"object\":{\"sha\":\"head1\"}}");
    reply(200, "{\"tree\":{\"sha\":\"tree0\"}}");
    reply(201, "{\"sha\":\"tree1\"}");
    reply(201, "{\"sha\":\"commit2345678\",\"html_url\":\"https://github.com/acme/app/commit/commit2345678\"}");
    reply(200, "{}");

    let text = github_commit_files(json!({
        "owner": "acme", "repo": "app", "branch": "feature/x", "message": "Change things",
        "files": [
            { "path": "a.txt", "content": "new a" },
            { "path": "dir/b.txt", "content": "new b" },
            { "path": "old.txt", "delete": true }
        ]
    }))
    .unwrap();

    assert_eq!(text, "Committed 3 file(s) to feature/x: commit2 https://github.com/acme/app/commit/commit2345678");
    let all = requests();
    let seen: Vec<_> = all.iter().map(|r| format!("{} {}", r.method, r.url.trim_start_matches("https://api.github.com/repos/acme/app"))).collect();
    assert_eq!(
        seen,
        [
            "GET /git/ref/heads/feature/x",
            "GET /git/commits/head1",
            "POST /git/trees",
            "POST /git/commits",
            "PATCH /git/refs/heads/feature/x"
        ]
    );
    assert_eq!(
        sent(2).json(),
        json!({ "base_tree": "tree0", "tree": [
            { "path": "a.txt", "mode": "100644", "type": "blob", "content": "new a" },
            { "path": "dir/b.txt", "mode": "100644", "type": "blob", "content": "new b" },
            { "path": "old.txt", "mode": "100644", "type": "blob", "sha": null }
        ] })
    );
    assert_eq!(sent(3).json(), json!({ "message": "Change things", "tree": "tree1", "parents": ["head1"] }));
    assert_eq!(sent(4).json(), json!({ "sha": "commit2345678", "force": false }));
}

#[test]
fn every_binary_file_adds_one_blob_request() {
    reply(200, "{\"object\":{\"sha\":\"head1\"}}");
    reply(200, "{\"tree\":{\"sha\":\"tree0\"}}");
    reply(201, "{\"sha\":\"blob-a\"}");
    reply(201, "{\"sha\":\"blob-b\"}");
    reply(201, "{\"sha\":\"tree1\"}");
    reply(201, "{\"sha\":\"commit2\"}");
    reply(200, "{}");

    github_commit_files(json!({
        "owner": "acme", "repo": "app", "branch": "main", "message": "Images",
        "files": [
            { "path": "a.png", "content": b64(&[1, 2, 3, 4]), "encoding": "base64" },
            { "path": "t.txt", "content": "text" },
            { "path": "b.png", "content": b64(&[9]), "encoding": "base64" }
        ]
    }))
    .unwrap();

    assert_eq!(requests().len(), 7);
    assert_eq!(sent(2).url, "https://api.github.com/repos/acme/app/git/blobs");
    assert_eq!(sent(2).json(), json!({ "content": b64(&[1, 2, 3, 4]), "encoding": "base64" }));
    assert_eq!(
        sent(4).json()["tree"],
        json!([
            { "path": "a.png", "mode": "100644", "type": "blob", "sha": "blob-a" },
            { "path": "t.txt", "mode": "100644", "type": "blob", "content": "text" },
            { "path": "b.png", "mode": "100644", "type": "blob", "sha": "blob-b" }
        ])
    );
}

#[test]
fn a_commit_beyond_the_limits_is_refused_before_any_request() {
    let many: Vec<Value> = (0..28).map(|i| json!({ "path": format!("f{i}.bin"), "content": b64(&[1]), "encoding": "base64" })).collect();
    let too_many = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": many })).unwrap_err();
    assert!(too_many.contains("at most 27") && too_many.contains("32 requests"), "{too_many}");

    let big = "x".repeat(2 * 1024 * 1024);
    let too_big = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": [{ "path": "big.txt", "content": big }] })).unwrap_err();
    assert!(too_big.contains("2 MiB"), "{too_big}");

    let big_binary = b64(&vec![7u8; 2 * 1024 * 1024]);
    let too_big_binary = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": [{ "path": "big.bin", "content": big_binary, "encoding": "base64" }] })).unwrap_err();
    assert!(too_big_binary.contains("2 MiB"), "{too_big_binary}");

    assert!(requests().is_empty());
}

#[test]
fn a_bad_commit_request_is_refused_before_any_request() {
    let base = |files: Value| json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": files });
    for (files, expected) in [
        (json!([]), "missing field 'files'"),
        (json!([{ "path": "../x", "content": "c" }]), "Invalid path: ../x"),
        (json!([{ "path": ".git/config", "content": "c" }]), "Invalid path: .git/config"),
        (json!([{ "path": "a", "content": "1" }, { "path": "/a", "content": "2" }]), "listed twice"),
        (json!([{ "path": "a" }]), "'content' is missing"),
        (json!([{ "path": "a", "content": "!!", "encoding": "base64" }]), "not base64"),
        (json!([{ "path": "a", "content": "c", "encoding": "latin1" }]), "Invalid encoding: latin1"),
    ] {
        let error = github_commit_files(base(files)).unwrap_err();
        assert!(error.contains(expected), "{expected}: {error}");
    }
    assert!(github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main..x", "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap_err().starts_with("Invalid branch"));
    assert!(requests().is_empty());
}

#[test]
fn a_failing_step_of_the_commit_stops_the_flow() {
    reply(200, "{\"object\":{\"sha\":\"head1\"}}");
    reply(404, "{\"message\":\"Not Found\"}");

    let error = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap_err();

    assert!(error.starts_with("GitHub answered 404 Not Found for GET /repos/a/b/git/commits/head1: Not Found"), "{error}");
    assert_eq!(requests().len(), 2);
}

#[test]
fn opens_a_pull_request() {
    reply(201, "{\"number\":7,\"html_url\":\"https://github.com/acme/app/pull/7\"}");

    let text = github_create_pull_request(json!({
        "owner": "acme", "repo": "app", "title": "Fix", "head": "fork:feature/x", "base": "main", "body": "Why", "draft": true
    }))
    .unwrap();

    assert_eq!(text, "Opened pull request #7: https://github.com/acme/app/pull/7");
    assert_eq!(sent(0).url, "https://api.github.com/repos/acme/app/pulls");
    assert_eq!(sent(0).json(), json!({ "title": "Fix", "head": "fork:feature/x", "base": "main", "body": "Why", "draft": true }));
    assert!(github_create_pull_request(json!({ "owner": "acme", "repo": "app", "title": "t", "head": "a b", "base": "main" })).is_err());
}

#[test]
fn gets_an_issue_in_short_form() {
    reply(
        200,
        &json!({
            "title": "It breaks", "state": "open", "user": { "login": "ann" }, "comments": 2,
            "labels": [{ "name": "bug" }, { "name": "p1" }], "assignees": [{ "login": "bob" }],
            "html_url": "https://github.com/acme/app/issues/12", "body": "Steps\n1. go"
        })
        .to_string(),
    );

    let text = github_get_issue(json!({ "owner": "acme", "repo": "app", "number": 12 })).unwrap();

    assert_eq!(
        text,
        "#12 It breaks [open, issue]\nby ann, 2 comment(s)\nlabels: bug, p1\nassignees: bob\nhttps://github.com/acme/app/issues/12\n\nSteps\n1. go"
    );
    assert_eq!(sent(0).url, "https://api.github.com/repos/acme/app/issues/12");
    assert_eq!(github_get_issue(json!({ "owner": "acme", "repo": "app", "number": "12/../x" })).unwrap_err(), "missing field 'number' (positive integer)");
}

#[test]
fn searches_issues_with_an_encoded_query() {
    reply(
        200,
        &json!({ "total_count": 41, "items": [{
            "number": 3, "state": "closed", "title": "Old bug", "html_url": "https://github.com/acme/app/issues/3",
            "repository_url": "https://api.github.com/repos/acme/app"
        }] })
        .to_string(),
    );

    let text = github_search_issues(json!({ "q": "repo:acme/app is:open label:\"good first issue\"&x", "max_results": 99 })).unwrap();

    assert_eq!(text, "41 found, showing 1\nacme/app#3 [closed] Old bug - https://github.com/acme/app/issues/3");
    assert_eq!(
        sent(0).url,
        "https://api.github.com/search/issues?q=repo%3Aacme%2Fapp%20is%3Aopen%20label%3A%22good%20first%20issue%22%26x&per_page=30"
    );
}

#[test]
fn creates_an_issue_and_comments() {
    reply(201, "{\"number\":9,\"html_url\":\"https://github.com/acme/app/issues/9\"}");
    reply(201, "{\"html_url\":\"https://github.com/acme/app/issues/9#issuecomment-1\"}");

    let created = github_create_issue(json!({ "owner": "acme", "repo": "app", "title": "New", "body": "Text", "labels": ["bug"] })).unwrap();
    let comment = github_add_comment(json!({ "owner": "acme", "repo": "app", "number": 9, "body": "Thanks" })).unwrap();

    assert_eq!(created, "Created issue #9: https://github.com/acme/app/issues/9");
    assert_eq!(comment, "Added a comment to #9: https://github.com/acme/app/issues/9#issuecomment-1");
    assert_eq!(sent(0).json(), json!({ "title": "New", "body": "Text", "labels": ["bug"] }));
    assert_eq!(sent(1).url, "https://api.github.com/repos/acme/app/issues/9/comments");
    assert_eq!(sent(1).json(), json!({ "body": "Thanks" }));
}

#[test]
fn a_missing_resource_is_an_error_with_githubs_message() {
    reply(404, "{\"message\":\"Not Found\"}");
    let error = github_get_issue(json!({ "owner": "acme", "repo": "app", "number": 1 })).unwrap_err();
    assert_eq!(
        error,
        "GitHub answered 404 Not Found for GET /repos/acme/app/issues/1: Not Found (GitHub also answers 404 when the token cannot see a private repository.)"
    );
}

#[test]
fn a_bad_token_and_a_missing_permission_are_told_apart() {
    reply(401, "{\"message\":\"Bad credentials\"}");
    reply(403, "{\"message\":\"Resource not accessible by personal access token\"}");

    let unauthorized = github_get_issue(json!({ "owner": "a", "repo": "b", "number": 1 })).unwrap_err();
    let forbidden = github_create_issue(json!({ "owner": "a", "repo": "b", "title": "t" })).unwrap_err();

    assert!(unauthorized.contains("Bad credentials") && unauthorized.contains("GITHUB_TOKEN"), "{unauthorized}");
    assert!(forbidden.contains("Resource not accessible") && forbidden.contains("lack the permission"), "{forbidden}");
}

#[test]
fn the_rate_limit_names_the_reset_time() {
    reply_with_headers(
        403,
        &[("X-RateLimit-Remaining", "0"), ("X-RateLimit-Reset", "1700000000")],
        "{\"message\":\"API rate limit exceeded for user ID 1.\"}",
    );
    reply_with_headers(429, &[("Retry-After", "60")], "{\"message\":\"You have exceeded a secondary rate limit.\"}");

    let primary = github_search_issues(json!({ "q": "x" })).unwrap_err();
    let secondary = github_search_issues(json!({ "q": "x" })).unwrap_err();

    assert!(primary.contains("API rate limit exceeded") && primary.ends_with("The rate limit is reached. It resets at 2023-11-14 22:13:20 UTC."), "{primary}");
    assert!(secondary.ends_with("The rate limit is reached. Retry after 60 seconds."), "{secondary}");
}

#[test]
fn a_refusal_of_the_host_is_passed_on() {
    fail("host evil.example is not in allowed_hosts");
    let error = github_get_issue(json!({ "owner": "a", "repo": "b", "number": 1 })).unwrap_err();
    assert_eq!(error, "request to https://api.github.com failed: host evil.example is not in allowed_hosts");
}

#[test]
fn names_that_could_leave_the_path_are_refused() {
    for (owner, repo) in [("..", "app"), ("acme", "a/b"), ("acme", ""), ("ac me", "app")] {
        assert!(github_get_issue(json!({ "owner": owner, "repo": repo, "number": 1 })).unwrap_err().starts_with("Invalid "));
    }
    assert!(github_read_file(json!({ "owner": "a", "repo": "b", "path": "x/../y" })).unwrap_err().starts_with("Invalid path"));
    assert!(github_read_file(json!({ "owner": "a", "repo": "b", "path": "x", "ref": "a..b" })).unwrap_err().starts_with("Invalid ref"));
    assert!(requests().is_empty());
}

fn prefix_config(prefix: Value) {
    set_config(json!({ "allowed_branch_prefix": prefix }));
}

const REFUSED: &str = "branch names must start with 'agent/'";

#[test]
fn create_branch_outside_the_prefix_is_refused_without_a_request() {
    prefix_config(json!("agent/"));

    let text = github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "feature/x", "base": "main" })).unwrap();

    assert_eq!(text, "branch 'feature/x' is not allowed for this agent: branch names must start with 'agent/' (config.allowed_branch_prefix)");
    assert!(requests().is_empty());
}

#[test]
fn create_branch_inside_the_prefix_works_as_before() {
    prefix_config(json!("agent/"));
    reply(200, "{\"object\":{\"sha\":\"abcdef1234567\"}}");
    reply(201, "{}");

    let text = github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "base": "main" })).unwrap();

    assert_eq!(text, "Created branch agent/x from main at abcdef1");
    assert_eq!(requests().len(), 2);
}

#[test]
fn create_branch_never_writes_to_its_base() {
    prefix_config(json!("agent/"));

    let text = github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "base": "agent/x" })).unwrap();

    assert_eq!(text, "branch 'agent/x' is the base branch; this agent may not write to the branch named in base");
    assert!(requests().is_empty());
}

#[test]
fn commit_outside_the_prefix_is_refused_without_a_request() {
    prefix_config(json!("agent/"));

    let text = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "main", "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap();

    assert!(text.contains("'main' is not allowed for this agent") && text.contains(REFUSED), "{text}");
    assert!(requests().is_empty());
}

#[test]
fn commit_inside_the_prefix_works_as_before() {
    prefix_config(json!("agent/"));
    reply(200, "{\"object\":{\"sha\":\"head1\"}}");
    reply(200, "{\"tree\":{\"sha\":\"tree0\"}}");
    reply(201, "{\"sha\":\"tree1\"}");
    reply(201, "{\"sha\":\"commit2345678\"}");
    reply(200, "{}");

    let text = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap();

    assert!(text.starts_with("Committed 1 file(s) to agent/x"), "{text}");
    assert_eq!(requests().len(), 5);
}

#[test]
fn pull_request_head_outside_the_prefix_is_refused_without_a_request() {
    prefix_config(json!("agent/"));
    for head in ["feature/x", "fork:agent/x", "Agent/x"] {
        let text = github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": head, "base": "main" })).unwrap();
        assert!(text.contains(&format!("head '{head}' is not allowed for this agent")) && text.contains(REFUSED), "{text}");
    }
    assert!(requests().is_empty());
}

#[test]
fn pull_request_from_the_prefix_into_any_base_works() {
    prefix_config(json!("agent/"));
    reply(201, "{\"number\":7,\"html_url\":\"https://github.com/a/b/pull/7\"}");

    let text = github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": "agent/x", "base": "release/1" })).unwrap();

    assert_eq!(text, "Opened pull request #7: https://github.com/a/b/pull/7");
    assert_eq!(sent(0).json()["base"], "release/1");
}

#[test]
fn pull_request_head_equal_to_base_is_refused() {
    prefix_config(json!("agent/"));

    let text = github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": "agent/x", "base": "agent/x" })).unwrap();

    assert_eq!(text, "head 'agent/x' is the base branch; this agent may not write to the branch named in base");
    assert!(requests().is_empty());
}

#[test]
fn names_that_pass_a_prefix_check_by_string_only_are_refused() {
    prefix_config(json!("agent/"));
    for bad in ["agent/", "agent/../main", "agent/a..b", "agent/a b", "agent/a\tb", "agent/a\nb", "/agent/x", "refs/heads/main", "refs/agent/x", "agent//x"] {
        let branch = github_create_branch(json!({ "owner": "a", "repo": "b", "branch": bad, "base": "main" })).unwrap();
        let commit = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": bad, "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap();
        let pull = github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": bad, "base": "main" })).unwrap();
        for text in [branch, commit, pull] {
            assert!(text.contains("is not allowed for this agent"), "{bad}: {text}");
        }
    }
    assert!(requests().is_empty());
}

#[test]
fn a_prefix_without_a_slash_is_compared_as_it_is_written() {
    prefix_config(json!("agent-"));
    reply(200, "{\"object\":{\"sha\":\"abcdef1234567\"}}");
    reply(201, "{}");

    assert!(github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "agent-x", "base": "main" })).unwrap().starts_with("Created branch"));
    assert!(github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "base": "main" })).unwrap().contains("must start with 'agent-'"));
}

#[test]
fn without_the_setting_nothing_changes() {
    for config in [json!({}), json!({ "allowed_branch_prefix": null })] {
        set_config(config);
        reply(200, "{\"object\":{\"sha\":\"abcdef1234567\"}}");
        reply(201, "{}");
        assert_eq!(
            github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "main2", "base": "main" })).unwrap(),
            "Created branch main2 from main at abcdef1"
        );
    }
    reply(201, "{\"number\":1,\"html_url\":\"u\"}");
    assert!(github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": "main", "base": "main" })).is_ok());
}

#[test]
fn an_empty_or_non_string_setting_is_an_error_before_any_request() {
    for bad in [json!(""), json!(5), json!(["agent/"]), json!(true)] {
        prefix_config(bad.clone());
        let branch = github_create_branch(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "base": "main" })).unwrap_err();
        let commit = github_commit_files(json!({ "owner": "a", "repo": "b", "branch": "agent/x", "message": "m", "files": [{ "path": "a", "content": "c" }] })).unwrap_err();
        let pull = github_create_pull_request(json!({ "owner": "a", "repo": "b", "title": "t", "head": "agent/x", "base": "main" })).unwrap_err();
        for error in [branch, commit, pull] {
            assert!(error.contains("config.allowed_branch_prefix"), "{bad}: {error}");
        }
    }
    assert!(requests().is_empty());
}
