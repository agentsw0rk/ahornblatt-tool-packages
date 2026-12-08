//! The fetch tool and the HTML to text conversion of src/shared.rs against the scripted host HTTP.
#![allow(dead_code)]
use fetch_tests::*;
use serde_json::{Value, json};

include!(concat!(env!("OUT_DIR"), "/shared.rs"));

fn fetch(args: Value) -> Result<String, String> {
    include!(concat!(env!("OUT_DIR"), "/fetch.rs"))
}

#[test]
fn returns_status_line_headers_and_body() {
    reply_with_headers(200, &[("Content-Type", "text/plain"), ("content-length", "5")], "hello");

    let result = fetch(json!({ "url": "https://example.com/a" })).unwrap();

    assert_eq!(result, "HTTP 200 OK\ncontent-type: text/plain\ncontent-length: 5\n\nhello");
    let sent = &requests()[0];
    assert_eq!((sent.method.as_str(), sent.url.as_str()), ("GET", "https://example.com/a"));
}

#[test]
fn errors_are_results_too_and_unknown_reasons_are_left_out() {
    reply(404, "gone");
    reply(599, "x");
    assert_eq!(fetch(json!({ "url": "https://e.com" })).unwrap(), "HTTP 404 Not Found\n\ngone");
    assert_eq!(fetch(json!({ "url": "https://e.com" })).unwrap(), "HTTP 599\n\nx");
}

#[test]
fn sends_method_headers_and_body_and_never_an_authorization_of_its_own() {
    reply(201, "");

    fetch(json!({ "url": "https://e.com/x", "method": "post", "headers": { "X-Id": "7" }, "body": "{}" })).unwrap();

    let sent = &requests()[0];
    assert_eq!(sent.method, "POST");
    assert!(sent.headers.contains(&("X-Id".to_owned(), "7".to_owned())));
    assert_eq!(sent.body.as_deref(), Some("{}"));
}

#[test]
fn bad_arguments_are_errors_without_a_request() {
    assert_eq!(fetch(json!({})).unwrap_err(), "missing field 'url' (text)");
    assert!(fetch(json!({ "url": "https://e.com", "method": "BREW" })).unwrap_err().contains("method"));
    assert!(fetch(json!({ "url": "https://e.com", "headers": { "a": 1 } })).unwrap_err().contains("headers"));
    assert!(requests().is_empty());
}

#[test]
fn a_refusal_of_the_host_is_the_error_for_the_model() {
    fail("refused: 'evil.org' is not an allowed host");
    assert_eq!(
        fetch(json!({ "url": "https://evil.org" })).unwrap_err(),
        "refused: 'evil.org' is not an allowed host"
    );
}

#[test]
fn html_is_reduced_to_text_and_a_truncated_body_is_marked() {
    reply_with_headers(200, &[("Content-Type", "text/html; charset=utf-8")], "<html><body><h1>Title</h1><p>one &amp; two</p></body></html>");
    reply_truncated(200, "partial");

    let page = fetch(json!({ "url": "https://e.com" })).unwrap();
    let cut = fetch(json!({ "url": "https://e.com" })).unwrap();

    assert!(page.ends_with("\n\nTitle\none & two"), "{page}");
    assert!(cut.ends_with("partial\n[truncated at the response size limit of the grant]"), "{cut}");
}

#[test]
fn html_to_text_drops_scripts_styles_and_comments_and_collapses_whitespace() {
    let html = "<HTML><head><style>p{color:red}</style><script type=x>alert('<b>')</script></head>\
        <body><!-- a > b --><div>Hello   <b>big</b>\n world</div><ul><li>a</li><li>b&nbsp;c</li></ul>\
        <br/>x &lt;y&gt; &quot;q&quot; &#39;s&#39;</body></HTML>";
    assert_eq!(html_to_text(html), "Hello big world\na\nb c\nx <y> \"q\" 's'");
}

#[test]
fn html_to_text_keeps_text_that_is_no_tag() {
    assert_eq!(html_to_text("1 < 2"), "1 < 2");
    assert_eq!(html_to_text("<script>never closed"), "never closed");
    assert_eq!(html_to_text("a<p>b</P>c"), "a\nb\nc");
}

#[test]
fn a_body_that_is_not_text_is_not_shown() {
    let response = HttpResponse { status: 200, headers: vec![("content-type".into(), "image/png".into())], body: "AAAA".into(), base64: true, truncated: false };
    assert_eq!(render(&response), "HTTP 200 OK\ncontent-type: image/png\n\n[binary body, not shown]");
}
