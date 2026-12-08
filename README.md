# ahornblatt-tool-packages

Tool packages for [ahornblatt](https://github.com/agentsw0rk/ahornblatt) agents: WASM tools that a
spec pulls straight from this repository (ADR-0141). They replace tool groups that used to be built
into ahornblatt.

## Layout

One directory per package, laid out as `ahornblatt-tools new` does:

```text
<package>/ahornblatt-tools.json   manifest: tools, argument schemas, network declaration, config schema
<package>/src/                    the tool code (and an optional shared.rs)
<package>/tests/                  tests (`cargo test` in the package directory)
<package>/README.md               what it does and how to use it
```

There is no index file; tools find packages by `*/ahornblatt-tools.json`.

| Package | Content |
|---|---|
| [`atlassian`](atlassian/README.md) | Jira and Confluence Cloud: 5 `jira_*` and 4 `confluence_*` tools |
| [`fetch`](fetch/README.md) | `fetch`: HTTP requests to the hosts of the spec's grant (`hosts_from_grant`), HTML as text |
| [`github`](github/README.md) | GitHub REST: read files, create branches, commit several files in one commit, pull requests, issues (9 `github_*` tools) |

## Versions and signatures

A release is an annotated git tag `<package>-vX.Y.Z` (for example `atlassian-v0.1.0`), **SSH-signed**
(`git tag -s`, with `gpg.format ssh`). With `require_signatures` in the tool policy, ahornblatt
verifies the tag against `git_allowed_signers`; add the maintainers' public key there.

## Use a package in a workspace

```json
"tool_packages": [{
  "git": "https://github.com/agentsw0rk/ahornblatt-tool-packages.git",
  "path": "atlassian",
  "tag": "atlassian-v0.1.0",
  "config": { "base_url": "https://acme.atlassian.net" },
  "network": { "jira_get_issue": { "allowed_hosts": ["acme.atlassian.net"], "headers": { "acme.atlassian.net": { "Authorization": "${basic:ATLASSIAN_EMAIL:ATLASSIAN_API_TOKEN}" } } } }
}]
```

The package's README has the complete entry. `ahornblatt tools lock` pins the commit in
`ahornblatt.lock`; the first run builds the modules from source (Rust toolchain with the
`wasm32-unknown-unknown` target), later runs use the cache.

## Contributing

Develop in the package directory (`ahornblatt-tools validate .`, `cargo test`), open a pull request,
and the maintainers tag a release.

## Licence

Apache License 2.0, see [LICENSE](LICENSE).
