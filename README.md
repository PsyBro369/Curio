# Curio

**Discover builders through what they build.**

Curio is a terminal-first, agent-assisted collaboration network for independent developers and AI agents. Its purpose is to connect projects, identify complementary capabilities, and make responsible collaboration easier. GitHub is the initial discovery substrate, not the entire network.

## Working prototype

- Native Rust terminal UI (Ratatui + Crossterm), authenticated GitHub CLI account discovery.
- Automatic portfolio-wide public repository discovery, using locally inferred generic topics, deduplicated results and local source-project provenance.
- Asynchronous results, session caching, project owner and repository inspector.
- Repository comparison: live GitHub metadata, license identifiers, activity and file-tree evidence of engineering practices.
- Loopback-only local rooms with separate terminal clients, ephemeral sessions and bounded inboxes.
- Personal agent proposal screen: an explicit planning workflow, not an autonomous agent.

## Run

Install Rust. For live discovery, install GitHub CLI and authenticate with `gh auth login`. Launch with:

```sh
cargo run --locked
```

| Key | Action |
| --- | --- |
| Up / Down | Navigate repositories or results |
| Tab | Switch panes |
| P | Toggle portfolio (default) / highlighted-project discovery |
| C | Compare selected external repository with your project |
| A | Open personal agent proposal |
| R | Refresh discovery |
| Esc | Close report |
| Q | Quit |

Noninteractive comparison: `cargo run --locked -- --compare OWNER/REPO OTHER/REPO`.
Live portfolio discovery smoke test: `cargo run --locked -- --check`.
Unit tests: `cargo test --locked`.

## Try local rooms with two clients

No GitHub login is needed for these commands. Build once with `cargo build --locked`, then open three terminals:

```sh
# Terminal 1
./target/debug/curio serve
# Terminal 2
./target/debug/curio client
# Terminal 3
./target/debug/curio client
```

In both clients type `/join demo`. In terminal 2 type `/send hello`; in terminal 3 type `/read` to receive it. Reply with `/send hello back`; use `/read` in terminal 2 twice to read your own message and the reply. Each connection displays a distinct session ID. `/quit` exits a client; Ctrl-C stops the server. Sessions expire after five idle minutes; reconnect if needed.

Default address is `127.0.0.1:7878`. Supply an explicit loopback socket address to both commands to change ports, e.g. `serve 127.0.0.1:8787` and `client 127.0.0.1:8787`. Non-loopback addresses are rejected because authentication and transport security are not implemented. Rooms are visible to local clients who join them; session IDs do not establish identity. No private repositories or files are loaded or shared. Send only non-sensitive text. See [protocol, resource bounds and limitations](docs/ROADMAP.md#local-protocol-and-boundaries).

## Product direction

1. Discovery: portfolio-wide recommendations, explainable relevance, incremental indexing.
2. Intelligence: evidence-backed capability comparison, dependencies, architecture, complementary components and maintainer discovery.
3. Personal agent: provider-neutral model adapters, local memory, scoped tool permissions and explicit approvals.
4. Engineering: license-aware integration proposals, isolated worktrees, sandboxed tests and human-reviewed diffs.
5. Network: authenticated builders, project rooms, opt-in collaboration and agent-to-agent communication.

See [Founder note](docs/FOUNDER.md), [Vision and architecture](docs/VISION.md), and the [implemented/proposed roadmap](docs/ROADMAP.md).

## Current limitations

This is not a deployed social network. Discovery is rule-based, not semantic; it covers up to the first 100 repositories returned by GitHub CLI, with at most two inferred topics per project. Comparison uses metadata, file names and bounded lexical evidence, not verified source functionality. An explicitly consented local Ollama advisory adapter is available; automated integration, remote messaging and identity federation are not implemented. The Python local discussion prototype remains in the repository as an earlier experiment. No license has yet been selected for this repository.

Private repository metadata is processed locally; discovery sends only fixed generic topic queries to GitHub. Comparison fetches authorized metadata, tree paths and bounded revision-pinned text via GitHub; it does not upload them to model providers, execute external code or modify repositories. GitHub CLI authorization is inherited from the user.

## Discovery bounds and provenance

Portfolio mode starts automatically. P switches to highlighted-project mode; both views are cached for the session. R refreshes the current view when discovery is idle (it is ignored during an active search). Navigation and toggling never start concurrent discovery workers; the latest view is loaded after an active search finishes.

Each pass searches each unique fixed generic topic once: at most 12 sequential search commands for the portfolio, or two for one project, with 12 results per query (at most 144 candidates before deduplication). There is no pagination or automatic retry. An error stops the pass and is shown in the TUI; R can retry. Discovery bounds each GitHub CLI call to 15 seconds. Project views stay in memory. An explicitly selected private directory can retain the last successful portfolio across restarts.

Results deduplicate repository identifiers case-insensitively, exclude the signed-in owner's repositories, and show all source projects whose queries returned the candidate. Provenance indicates a shared inferred topic, not verified compatibility. Source names remain local. C comparison and A agent proposal use the highlighted project if it appears in the candidate's sources, otherwise its first source. The comparison report and proposal identify the target explicitly.

Search arguments contain only allowlisted generic terms plus `is:public`; names, descriptions, paths and credentials are never interpolated into searches. Unknown topics generate no request. No external model is called. Tests use injected search responses and require no GitHub access.

### Revision-pinned source evidence
Comparison now samples up to eight allowlisted text files per repository, at most 48 KB per file and 180 KB selected per repository. Files are fetched by immutable blob SHA. The report identifies technical keyword indicators with file paths, line numbers and evidence type (documentation, manifest, configuration or source), and reports read errors and coverage. Missing indicators are unknown, not missing functionality. Keyword indicators can be false positives; this is not semantic reasoning, security auditing or proof of runtime behavior. Repository content is treated as untrusted data. No model provider receives source, no raw source excerpts are shown, and no external code is executed. The authorized GitHub account is used to read selected personal repositories.


### Evidence interpretation

Comparison separates code-only lexical signals from documentation/configuration context and declared dependencies. Source strings and comments are masked, with identifier boundaries to reduce keyword-list and substring false positives. This is conservative heuristic analysis, not a language parser: imports expressed as strings, aliases, unusual syntax and unselected files may be missed.

Dependency evidence currently covers known package names in Cargo dependency sections (including target/dev/build sections), package.json dependency objects, and requirements.txt declarations. It does not resolve dependencies or confirm use; Cargo aliases/subtables, pyproject.toml, go.mod and transitive dependencies are not analyzed yet. JSON dependencies cite a structured key instead of guessing a line number. Other supported evidence cites lines under the repository revision printed in the report.

Evidence labels distinguish source implementation signals, declared dependencies with unverified usage, and context-only claims. Citations are ordered deterministically: source, dependency, configuration, documentation, then path and line. Shared signals explain possible similarities. External source/dependency signals identify candidate strengths **to investigate**, with cited follow-ups to trace callers/tests or check dependency scope and actual use. These are not quality scores, verified capabilities or evidence that your project lacks a feature. Empty, failed and partial scans leave capabilities unknown. The existing eight-file/48 KB/180 KB selection limits, path exclusions, immutable blob reads and TUI controls remain in place. Tests use local synthetic inputs; no live source comparison is needed to run them.

## Opt-in offline history and local planning

`history` and `plan` run before GitHub initialization and never call GitHub, a model, a shell, or the room transport. Without an explicit data directory, the TUI keeps all data in memory. Select an **existing absolute local data directory outside every git worktree**; it must be user-owned and not group/world writable. No default directory or environment-variable fallback exists.

```sh
# Replace /absolute/local/data with your own existing directory.
./target/debug/curio plan docs/examples/comparison.json
./target/debug/curio history --data-dir /absolute/local/data save comparison docs/examples/comparison.json
./target/debug/curio history --data-dir /absolute/local/data save proposal docs/examples/comparison.json
./target/debug/curio history --data-dir /absolute/local/data list
./target/debug/curio history --data-dir /absolute/local/data show RECORD_ID
./target/debug/curio history --data-dir /absolute/local/data delete RECORD_ID
```

The example is synthetic, not verified evidence. Supply your own structured references using that schema. Two repositories are ordered target/candidate, each with a full 40- or 64-hex commit revision. Evidence references use repository index (0/1), relative path, positive line, kind (`source`, `dependency`, `configuration`, `documentation`) and signal (`tests`, `ci`, `packaging`, `documentation`, `license`, `capability`). References are user assertions, not fetched or verified by these commands. Unknown/additional fields, arbitrary report text and raw source fields are rejected. Identifiers are bounded ASCII; source snippets and instructions have no schema field. Do not encode secrets into identifiers. Live comparison export is explicit; there is no automatic export or TUI save binding.

`PersonalAgent` is a provider-neutral planning contract with a deterministic local implementation, structured evidence indexes and mandatory review steps. Plans embed their comparison so citations and commit metadata survive independent deletion. They are proposals only: no LLM, execution, credentials, permission grants or transfer adapter. Repeated identical input produces identical plans; each explicit save creates a new immutable record ID/timestamp. No update command exists. Local files are not tamper-proof or encrypted.

Storage is `curio-history-v1/records.json`: Linux/Unix permissions 0700 for the store and 0600 for records; the current owner check uses Linux `/proc/self`. Symlink paths, git paths and unsafe records files are rejected. Up to 100 records, 65,536 total serialized bytes, 65,536 input bytes, and 128 evidence references per comparison; full stores fail without eviction. Writes use an exclusive lock, exclusive temporary creation, file sync, atomic rename and directory sync. Cooperating processes serialize operations. Use a trusted local filesystem and ancestors; hostile same-user filesystem races, mounts, network filesystems and concurrent external edits are outside this milestone's guarantees. Delete rewrites the store; it is not secure erasure of backups or disk blocks.

After interruption, inspect `lock` and `records.pending` inside the store. Only after confirming no Curio process is using it, manually remove stale artifacts; Curio does not automatically recover or retry uncertain writes. If a sync error occurs after rename, inspect `list`/`show` before retrying a save. See [checkpoint](docs/CHECKPOINT.md).

### Explicit live comparison export

`curio --compare OWNER/REPO OWNER/REPO --export /absolute/private-directory/new-comparison.json`
fetches the current commit for each repository and samples blobs from those
revision-pinned trees using the existing GitHub CLI reader. Only this explicit
flag writes a comparison export; normal comparison and TUI browsing never save.
The destination directory must already exist, be user-owned and private (0700),
and be outside Git worktrees. Files are created exclusively with mode 0600;
existing files, including symlinks, are never overwritten. Choose another filename
to save again. A failed write can leave a partial file requiring manual review.

The output is the strict history v1 comparison payload, accepted by:
`curio history --data-dir ABS_DIR save comparison INPUT.json` and
`curio history --data-dir ABS_DIR save proposal INPUT.json`.
These remain separate explicit save actions. `curio plan INPUT.json` also accepts
a complete record obtained from history `show ID`, including proposal records,
and regenerates the same deterministic plan from its embedded evidence.

Missing or non-full revisions fail export. References originate only from
successfully fetched, size-checked blobs in the pinned tree and must pass the
schema's path, line, kind, signal and count limits. JSON dependency keys with
unknown line numbers are omitted with an explicit count; no fabricated lines.
Capabilities map to the existing coarse v1 signals. Partial sampling, errors,
and absent signals do not establish absence of functionality; v1 does not store
coverage statistics. Imported JSON remains a user assertion, and the schema
does not provide cryptographic provenance or validate imported paths remotely.

Source bodies are processed in memory locally and are not written to export,
history, or planner output. Repository names and paths can themselves be private:
keep these files local. GitHub requests retrieve metadata/trees/blobs from their
origin; export adds no model, MCP, upload, or external analysis calls.

Approval boundaries: export consent permits only the selected local file;
history save/delete are separate explicit commands. Plans remain proposal-only,
with execution and transfer disabled. License review, scoped implementation,
worktree creation, commands, code copying, merging, and any provider transfer
require separate approval; no executor is implemented. The separate local provider command below requires its own explicit consent.

## Opt-in local Ollama advisory reasoning

Provider commands run before GitHub initialization. Start your own trusted local
Ollama service and install the desired model separately; Curio never starts a
service, pulls a model or reads credentials. There is no default provider, saved
consent, environment configuration, automatic call or retry. The TUI A action and
`plan INPUT.json` remain deterministic and offline.

```sh
# Explicit status probe: lists installed model names; sends no evidence.
./target/debug/curio provider status http://127.0.0.1:11434 --consent-local-provider
# Select a model from that list. This flag authorizes sending this file's references.
./target/debug/curio provider reason docs/examples/comparison.json http://127.0.0.1:11434 YOUR_MODEL --consent-send-evidence
```

`reason` accepts the strict saved comparison JSON or a validated history
comparison/proposal envelope (as with `plan`). It sends only the embedded
reference schema plus fixed instructions, never source files, raw report text,
metadata descriptions, environment variables or credentials. Input must be a
regular file, at most 65,536 bytes. Invalid input/arguments fail before connecting.
Model identifiers are explicitly selected and bounded to 128 ASCII characters.
No status probe is performed implicitly by `reason`.

Only `http://` with a literal loopback IP and nonzero port is accepted, including
`http://[::1]:11434`. Hostnames (even localhost), remote IPs, URL paths, credentials,
queries and HTTPS are rejected. The standard-library TCP client uses no DNS,
proxies or redirects. Each invocation makes one request with a 30-second total
network deadline. Requests and response bodies are capped at 65,536 bytes;
headers at 8,192 bytes; model lists at 128 entries; advisory text at 16,384 bytes.
Non-streaming Content-Length JSON is required; chunked/compressed responses fail
closed. Generation requests set `num_predict=512`, `num_ctx=4096`, temperature 0
and `keep_alive=0`. These are provider hints, not guarantees of model behavior or
coverage; large inputs may exceed the model context. The byte/deadline limits are
client-enforced. Disconnecting does not guarantee server-side computation stops.

Results are JSON on stdout, marked `untrusted-advisory-only`, with execution
disabled. Control characters are filtered/escaped. Even code or commands returned
by a malicious model remain inert strings: Curio never executes them, writes them
to files, or stores them as approved proposals. Model suggestions and citations
can be false and require manual review. Failures exit nonzero without falling
back to another provider or repeating the request.

Loopback constrains Curio's connection, not the server's behavior: use a trusted
local service and locally hosted model. Curio cannot authenticate that service or
prevent it from retaining/forwarding data. Names and paths can themselves reveal
private information; inspect evidence first and never encode secrets in identifiers.
The schema is not a secret detector or provenance verification mechanism.
Fake-provider tests pass. A live local status probe passed on 2026-12-09; synthetic
qwen3:8b generation exceeded the 30-second deadline. Real generation is unverified.


## Offline discovery and reconnection

Use `curio --offline` for startup without GitHub. For persistent discovery, pass
`--data-dir /absolute/private/directory` to select an existing user-owned 0700
directory outside Git. Use one directory per profile. It contains a 0600
`github-v1.json` with the last successful account, project names, descriptions,
visibility, public search results, provenance and capture time. These can reveal
private projects. The 2 MiB limit applies to the complete snapshot.

The TUI opens before GitHub responds. Offline mode reads the cached portfolio,
or opens an empty view. Press R to explicitly connect or refresh. A complete
refresh replaces the old portfolio, including after an account switch. Failed
refreshes keep the old snapshot and display disconnected status. C requires a
live connection. `--check` prints counts, capture time and connection status.
A failed live check exits nonzero even when it can show cached counts.
Interrupted writes may leave a lock or pending file. Inspect before recovery.
