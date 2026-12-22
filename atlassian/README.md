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
| `jira_update_fields` | set fields of an issue (`fields`: field id to string, number, boolean or list of strings); only fields in `config.allowed_fields`, at most 20 fields and 16 KiB |
| `confluence_search_pages` | search with CQL |
| `confluence_get_page` | read a page in storage format |
| `confluence_create_page` | create a page in a space (by key), optionally below a parent |
| `confluence_update_page` | replace title and content (version + 1) |

Every result is `HTTP <status>\n<body>`, also for errors, so the model sees what went wrong. An
invalid issue key or page ID is answered with `Invalid <field>: <value>` without a request. A request
that the configuration forbids (see below) is refused the same way, as plain text without a request, for
example `transition to 'Done' is not allowed for this agent (allowed: In Progress, Review)` or
`field 'summary' is not allowed for this agent (allowed: labels)`.

## Restrict what an agent may change

Two optional `config` settings (lists of exact, case-sensitive names; entries are trimmed):

- `allowed_transitions`: the target statuses `jira_transition_issue` may set. The name the model gives is
  checked before the transitions are looked up, and the target status of the chosen transition is
  checked again before the move, so a transition name cannot lead around the list. `[]` refuses every
  transition; **absent keeps the old behavior (all transitions allowed)**. Set it for agents that must
  not make every move (for example the software factory leaves out the human approval steps).
  Pass the target status name (`Done`), not the transition name.
- `allowed_fields`: the field ids `jira_update_fields` may set (`labels`, `customfield_10042`, ...).
  **Required for that tool**: without it the tool refuses every call. `status`, `assignee`, `reporter`,
  `project` and `issuetype` are refused even when listed.

A setting that is not a list of strings makes the tool fail with `config.<name> must be a list of
strings`. Jira's own permissions still apply on top; these lists only narrow what the agent can ask for.

## Use it in a spec

```json
"tool_packages": [
  {
    "git": "https://github.com/agentsw0rk/ahornblatt-tool-packages.git",
    "path": "atlassian",
    "tag": "atlassian-v0.2.0",
    "config": {
      "base_url": "https://acme.atlassian.net",
      "allowed_transitions": ["In Progress", "In Review"],
      "allowed_fields": ["labels", "customfield_10042"]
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
      "jira_update_fields": {
        "allowed_hosts": [
          "acme.atlassian.net"
        ],
        "methods": [
          "PUT"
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
