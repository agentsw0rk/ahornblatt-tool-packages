# github

GitHub through the REST API as a tool package (ADR-0141 stage 5): read files, create branches, commit
several files in one commit, open pull requests, read, search and create issues. It complements the
built-in git tools and does not replace them.

| Tool | Does | Requests |
|---|---|---|
| `github_read_file` | `{ owner, repo, path, ref? }`: a text file (up to 1 MiB; binary files are reported, not shown) | 1 |
| `github_list_directory` | `{ owner, repo, path?, ref? }`: the entries of a directory (default: the root) | 1 |
| `github_create_branch` | `{ owner, repo, branch, base }`: a new branch at the head of `base` | 2 |
| `github_commit_files` | `{ owner, repo, branch, message, files }`: create, update and delete files in ONE commit on an existing branch (Git Data API) | 5 + 1 per binary file |
| `github_create_pull_request` | `{ owner, repo, title, head, base, body?, draft? }` | 1 |
| `github_get_issue` | `{ owner, repo, number }`: title, state, labels, assignees, text (issue or pull request) | 1 |
| `github_search_issues` | `{ q, max_results? }`: GitHub search syntax, for example `repo:acme/app is:open label:bug` | 1 |
| `github_create_issue` | `{ owner, repo, title, body?, labels? }` | 1 |
| `github_add_comment` | `{ owner, repo, number, body }`: comment on an issue or pull request | 1 |

`files` of `github_commit_files` is a list of `{ path, content?, encoding?, delete? }`: `content` is the
complete new text (`encoding` `utf-8`, the default) or base64 for a binary file; `delete: true` removes the
file. Text goes inline into the tree; only binary files cost a blob request each. The commit does not
force the branch update, a file mode is always `100644` (an executable file loses its bit).

## Limits

A tool call may send 32 requests and one request body may hold 2 MiB of JSON. `github_commit_files`
therefore takes any number of text files and up to 27 binary files, together at most 2 MiB. It
checks this before the first request and refuses a larger commit with a message naming the limit
(split it into several commits). Reading a file over 1 MiB is not possible with the contents API;
the answer of a read is bounded by `max_response_bytes` of the grant (1 MiB by default, raise it
in the grant for files close to the limit, which arrive about a third larger as base64).

## Use it in a spec

```json
"tool_packages": [{
  "git": "https://github.com/agentsw0rk/ahornblatt-tool-packages.git",
  "path": "github",
  "tag": "github-v0.2.2",
  "config": { "allowed_branch_prefix": "agent/" },
  "network": {
    "github_read_file": {
      "allowed_hosts": ["api.github.com"],
      "methods": ["GET"],
      "headers": { "api.github.com": {
        "Authorization": "Bearer ${GITHUB_TOKEN}",
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "ahornblatt-github-package"
      } }
    }
  }
}]
```

Every tool needs its own grant (use `tools` to select some and grant only those). The package declares
`api.github.com`, the variable `GITHUB_TOKEN` and the methods of each tool; *Add to spec* in the studio fills in
the grant with the header templates; a broader grant is narrowed to the declaration.
The host builds the `Authorization` header, the module and the model never see the token. Set
`GITHUB_TOKEN` as a variable or secret.

`api.github.com` refuses a request without a `User-Agent` header (403 "Request forbidden by administrative
rules"), so since 0.2.2 every tool declares one; a grant written for 0.2.1 or older needs the header added by hand.

Methods per tool: `GET` for read file, list directory, get issue and search; `POST` for create pull
request, create issue and add comment; `GET, POST` for create branch; `GET, POST, PATCH` for commit files.

`config.base_url` is optional (default `https://api.github.com`). For GitHub Enterprise Server set
`https://<host>/api/v3` and name that host in the grant; the manifest only declares `api.github.com`
today, so a host of your own is narrowed away until the package declares it.

## Restrict the branches an agent writes to

`config.allowed_branch_prefix` (a string, for example `agent/`; exact and case-sensitive, not trimmed) limits
the branches that the writing tools accept:

- `github_create_branch`: `branch` must start with the prefix.
- `github_commit_files`: `branch` must start with the prefix.
- `github_create_pull_request`: `head` must start with the prefix (so `owner:branch` of a fork is refused);
  `base` stays free, it is the branch the pull request targets. `head` equal to `base` is refused.
- `github_create_branch` also refuses a `branch` equal to `base`. `github_commit_files` has no `base`
  argument; it can only write to a branch with the prefix, and a branch of the prefix is never the
  protected branch the work is merged into.

A name that is only the prefix, contains `..`, `//`, whitespace or control characters, starts with `/` or
`refs/` is refused as well, so `agent/../main` cannot pass. The refusal is the text of the result, sent
before any request, for example
`branch 'main' is not allowed for this agent: branch names must start with 'agent/' (config.allowed_branch_prefix)`
or `head 'agent/x' is the base branch; this agent may not write to the branch named in base`.
An empty or non-string value makes the tools fail with an error that names `config.allowed_branch_prefix`.

**Absent keeps the old behavior (every branch is allowed).** Set it for any agent that writes, together
with a token that cannot push to protected branches; the prefix is a guard in the tool, GitHub's own
branch protection still applies on top.

## Token permissions

Use a fine-grained personal access token (or a GitHub App installation token) for the repositories
the agent works on, with the least permissions of the tools you grant. `Metadata: read` is always there.

| Tool | Repository permission |
|---|---|
| `github_read_file`, `github_list_directory` | Contents: read |
| `github_create_branch`, `github_commit_files` | Contents: read and write |
| `github_create_pull_request` | Pull requests: write (and Contents: read) |
| `github_get_issue`, `github_search_issues` | Issues: read (Pull requests: read for pull requests) |
| `github_create_issue`, `github_add_comment` | Issues: write (a comment on a pull request also works with Pull requests: write) |

A wrong or missing permission answers `403 Resource not accessible …`; an unknown or invisible repository
answers 404. Errors reach the model as `GitHub answered <status> <reason> for <request>: <message>`; when
the rate limit is reached the text adds the time it resets (or `Retry-After`).

## Built-in git or this package

| | built-in git tools (`builtin_tools.git`) | package `github` |
|---|---|---|
| Works on | a local clone in the agent's working directory | the repository on GitHub, no clone |
| Needs | the `git` program, disk, `GIT_TOKEN` | only `api.github.com` and a token |
| Good for | running tests or builds on the files, large changes, any git host | small, reviewable changes by API (docs, config, a few files), pull requests, issues |
| Also | push policy, workload identity | each commit is one atomic API sequence, nothing stays on disk |

Typical flow without a clone: `github_create_branch`, `github_commit_files`, `github_create_pull_request`. If the
agent has to run code on the change, check out with the built-in git tools instead.

## Develop

```sh
ahornblatt-tools validate github   # manifest and sources, no build
cd github && cargo test            # tests/: the tool bodies against a scripted stand-in for the host's HTTP
```

`src/shared.rs` holds the request helper, the error texts (status, GitHub's message, rate limit hint),
base64 handling and the name, path and ref checks; `src/<tool>.rs` is the body of one tool. The package
needs an ahornblatt with ADR-0141 stage 1 (`config`, `shared.rs`, `url_encode`).
