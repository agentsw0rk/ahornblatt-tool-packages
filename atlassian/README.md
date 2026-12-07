# atlassian

Jira and Confluence Cloud tools for ahornblatt agents, as one tool package (ADR-0141 of ahornblatt). It
replaces the built-in Jira and Confluence tool groups; the tool names, descriptions, argument
schemas and results are the same.

| Tool | Does |
|---|---|
| `jira_search_issues` | search issues with JQL (key, summary, status, assignee) |
| `jira_get_issue` | read an issue |
| `jira_create_issue` | create an issue (the description as plain text, sent as ADF) |
| `jira_add_comment` | add a comment |
| `jira_transition_issue` | move an issue to another status (by transition or target status name) |
| `confluence_search_pages` | search with CQL |
| `confluence_get_page` | read a page in storage format |
| `confluence_create_page` | create a page in a space (by key), optionally below a parent |
| `confluence_update_page` | replace title and content (version + 1) |

Every result is `HTTP <status>\n<body>`, also for errors, so the model sees what went wrong. An
invalid issue key or page ID is answered with `Invalid <field>: <value>` without a request.

## Use it in a spec

```json
"tool_packages": [
  {
    "git": "https://github.com/agentsw0rk/ahornblatt-tool-packages.git",
    "path": "atlassian",
    "tag": "atlassian-v0.1.0",
    "config": {
      "base_url": "https://acme.atlassian.net"
    },
    "network": {
      "jira_search_issues": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "jira_get_issue": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "jira_create_issue": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "POST"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "jira_add_comment": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "POST"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "jira_transition_issue": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET",
          "POST"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "confluence_search_pages": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "confluence_get_page": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "confluence_create_page": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET",
          "POST"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      },
      "confluence_update_page": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "GET",
          "PUT"
        ],
        "headers": {
          "acme.atlassian.net": {
            "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}"
          }
        }
      }
    }
  }
]
```

- `git`, `path` and `tag` pick the package and its version; the lockfile (`ahornblatt.lock`) pins the
  commit. The tag is signed (see the repository README); with `require_signatures` the signer must be
  in the policy's `git_allowed_signers`.
- `config.base_url` is your site. It must be a host the grants allow (`acme.atlassian.net` above); a
  pasted `.../wiki` URL is reduced to scheme and host.
- Each tool needs its own grant under `network` (use `tools` to select only some of them and give
  grants for those). The package declares `*.atlassian.net` and the two variables; a grant for any other
  host is narrowed away. The header template `${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}` makes the
  host build the `Authorization` header: the module and the model never see the token. Set both
  variables as secrets (an Atlassian account email and an API token from
  https://id.atlassian.com/manage-profile/security/api-tokens).

## Develop

```sh
ahornblatt-tools validate .   # manifest and sources, no build
cargo test                    # tests/: the tool bodies against a scripted stand-in for the host's HTTP
ahornblatt-tools pack .       # builds the WASM modules (needs the wasm32-unknown-unknown target)
```

`src/shared.rs` holds the helpers every tool uses (site from `config`, the request, ADF, key checks);
`src/<tool>.rs` is the body of one tool. Sources may use no `mod`, `unsafe`, attributes or doc
comments (`///`); the build checks that. `Cargo.toml` and `tests/support/` exist only for `cargo test`.

The package needs an ahornblatt with ADR-0141 stage 1 (`config`, `shared.rs`, `url_encode`).
