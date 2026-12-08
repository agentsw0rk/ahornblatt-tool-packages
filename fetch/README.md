# fetch

The `fetch` tool of ahornblatt agents as a tool package (ADR-0141 stage 4). It replaces the built-in
`fetch` group and `builtin_tools.fetch`; the tool name, description, arguments and result text are the
same (`HTTP <status> <reason>`, `content-type`, `content-length`, a blank line, the body; HTML reduced
to its text).

| Tool | Does |
|---|---|
| `fetch` | `{ url, method?, headers?, body? }`: one HTTP request, the result as text |

## The hosts come from the grant

The tool declares `"hosts_from_grant": true` instead of a host list: it may call exactly the hosts the
spec's network grant lists, nothing else. That is the review of this package: the grant is explicit
hosts (exact or `*.domain`, never `*`, at least one), bounded by the workspace policy
`allowed_network_hosts`. All guard rules of ahornblatt apply as for every tool: https only unless the
host is also under `insecure_http`, redirects are checked again on every hop (never from https to
http), no private or loopback addresses unless the host is listed exactly.

## Use it in a spec

```json
"tool_packages": [
  {
    "git": "https://github.com/agentsw0rk/ahornblatt-tool-packages.git",
    "path": "fetch",
    "tag": "fetch-v0.1.0",
    "network": {
      "fetch": {
        "allowed_hosts": ["example.com", "*.wikipedia.org"],
        "headers": { "api.miro.com": { "Authorization": "Bearer ${MIRO_TOKEN}" } },
        "auth": { "wiki.internal": { "spiffe": { "mode": "jwt", "id": "spiffe://example.org/ns/wiki/sa/wiki", "audience": "wiki" } } },
        "max_response_bytes": 5242880
      }
    }
  }
]
```

(The `headers` and `auth` keys must be hosts of `allowed_hosts`; the example lists them only to show the
form.) What used to be `builtin_tools.fetch` moves into the grant:

| Built-in | Grant |
|---|---|
| `allowed_hosts` | `allowed_hosts` |
| `allow_http` | `insecure_http` (per host) |
| `headers` | `headers` (`${NAME}` secrets as before) |
| `auth` (SPIFFE) | `auth` (same table) |
| body limit 1 MiB | `max_response_bytes` (default 1 MiB, the policy bounds it) |

## Differences from the built-in tool

- The tool description no longer lists the hosts (the package cannot know them); a refused host is
  answered with the host's refusal text.
- A header of the model with the name of a grant header is replaced by the host without a note in
  the result.
- A body that is not text is shown as `[binary body, not shown]`.
- A truncated body ends with `[truncated at the response size limit of the grant]`.

## Development

`ahornblatt-tools validate fetch`, and `cargo test` in this directory (tests/fetch.rs runs the code
bodies against a scripted stand-in for the host HTTP, including the HTML conversion of
`src/shared.rs`).
