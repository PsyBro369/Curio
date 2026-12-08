# Final handoff — 2026-12-09 01:38 IST

Interactive Codex process stopped at user request (reported 10% quota remaining; not independently verified). No new Codex session launched. Offline discovery and provider changes retained. Independent final validation: 35 tests passed, locked Rust build passed, diff whitespace check passed. Real Ollama generation remains unverified after the earlier 30-second timeout; local status and fake-provider tests passed. Next priorities: persistent agent configuration, scoped approvals, isolated worktrees, authenticated remote connectivity. GitHub synchronization requires working network.

---

# 2026-12-09 — Offline discovery

TUI starts before GitHub access and supports explicit offline startup. The private
opt-in cache persists only complete portfolio refreshes. R reconnects. A failed
refresh preserves cached results. Tests exercise restart, account switch, missing
CLI, malformed cache, permissions, symlinks and an active writer lock. The full
suite passed with a normal temporary directory outside Git. The Codex sandbox
places a .git marker under /tmp, where the storage guard correctly denies access.

---

# 2026-12-09 — Ollama review and live validation

Reviewed and preserved the pre-existing uncommitted adapter. `cargo test --locked`
PASS (33 tests), `cargo build --locked` PASS. Live status on the explicitly selected
127.0.0.1:11434 service PASS (two installed models). Synthetic fixture generation
with qwen3:8b FAIL: `provider header incomplete or timed out` at the enforced
30-second deadline. End-to-end real generation remains unverified; no timeout
relaxation, model installation, service launch, private-source transfer or retry.
Fake-provider generation and malicious-response tests PASS. Original eight changed
files archived and verified outside Git before edits. No reliable Codex quota
percentage is exposed by available tool telemetry; the 5% cutoff cannot be enforced.

Next: offline-first startup, opt-in private persistent GitHub cache, explicit
reconnection, persistent agent settings without saved consent, scoped engineering
approval and isolated worktree operations.

---

# Curio explicit local Ollama checkpoint

Implemented a separate `provider status` / `provider reason` CLI and local Ollama
adapter in `src/provider.rs`. Status requires local-provider consent; reasoning
requires evidence-transfer consent and an explicit endpoint/model. Only strict
saved reference payloads or validated history envelopes are accepted. The
existing deterministic planner, history schema, discovery and TUI remain separate.
No dependencies or lockfile changes.

Transport uses std TCP to literal loopback HTTP sockets only, with no DNS, proxy,
redirect, retry, credentials or service launch. Enforced bounds: 30-second total
network deadline, 8 KiB headers, 64 KiB request/response bodies, 16 KiB advisory,
128 model names and 128-byte model identifiers. Requires non-streaming JSON with
Content-Length; unsupported encodings fail closed. Generation requests bound
prediction/context through Ollama options; provider compliance is not assumed.

Output is untrusted advisory JSON on stdout only, never executable actions,
files, history proposals or permission grants. Raw source and arbitrary input
fields are rejected before transport. Imported evidence still has no verified
provenance; identifiers can contain sensitive information. Use trusted regular
files and a trusted local service: no hostile filesystem race or server identity,
retention, forwarding, cancellation or model correctness guarantee is claimed.

Validation: fake loopback providers cover request contents, model selection,
consent, endpoint restrictions, response bounds, invalid JSON/framing/status,
redirect rejection, timeout, unavailable service, and inert malicious output.
CLI tests run with empty PATH and prove missing consent, invalid source input and
offline planning do not connect. All fixture files remain inside the repository.
`cargo test --locked`: PASS (33 tests). `cargo build --locked`: PASS.
`git diff --check`: PASS. No real model calls, external MCPs, commit/push or changes
outside the repository. Real Ollama compatibility is NOT RUN.

Pending: authorized real-service compatibility check, TUI provider consent/review,
richer coverage/context budgeting, provenance and schema work. Keep provider
output separate from deterministic approved proposal records.

---

Previous milestone record (provider absence statements below are historical):

# Curio bounded live export checkpoint

Implemented: explicit `curio --compare OWNER/REPO OWNER/REPO --export NEW_ABSOLUTE_FILE`.
Comparison dispatch now occurs before account/discovery initialization. Normal
comparison and TUI browsing remain unsaved. Existing room and history functionality
remain available; no dependency or lockfile changes.

The export uses the actual snapshot/collector pipeline: resolved full commit
revisions, pinned tree blob requests, bounded local lexical analysis, successful
blob size checks, strict v1 reference validation, deterministic ordering and
deduplication. Missing revisions fail closed. JSON dependency-key hits with
unknown lines are omitted and counted. No raw source, descriptions, arbitrary
terms or prose enter the payload. Existing schema limits remain: two repositories,
128 references, 65,536 serialized bytes, bounded identifiers and lines.
Oversized results fail rather than silently truncate.

Exports require an explicit new filename in an existing private user-owned
directory outside Git. Exclusive creation and mode 0600 prevent overwrites,
including dangling symlinks. Failed writes may leave a partial file; inspect and
choose a new filename rather than retry blindly. No hostile same-user race or
cryptographic-integrity guarantee is claimed. Trusted local filesystem required.

Existing strict history save/list/show/delete and deterministic LocalPlanner are
preserved. `plan INPUT.json` now accepts saved comparison or proposal record
envelopes, validates them, and plans from embedded evidence. Export files can be
explicitly imported with history save. No automatic history persistence.

Approval boundaries: exporting authorizes only that local file. History saving
and deletion require their own explicit commands. Proposals cannot authorize
execution or transfer. License decisions, scoped edits, worktrees, commands, code
copying, merges and external provider transfer require separate approval. No
executor, model adapter, external MCP call or upload was added.

Validation uses local fixtures only, including collector-to-schema mapping,
missing revisions, malformed paths, omission of unlocated references, exclusion
of private source/metadata, exclusive file creation, symlink rejection, private
permissions, planning from saved records, and CLI rejection before GitHub access.
Existing discovery, evidence, history and room tests remain included.
All fixtures write under this repository's target directory. A real remote
comparison and public export to an external data directory were NOT RUN: this
task prohibits external private-source calls and changes outside the repository.

Verification: `cargo test --locked` PASS (29 tests), `cargo build --locked` PASS,
`git diff --check` PASS.

Pending: TUI save/review controls; richer schema for dependency keys and coverage;
cryptographic provenance verification; schema migration; crash fault injection
and hostile-filesystem hardening; typed provider protocol and explicit provider
consent UI. Imported payloads are assertions, not verified provenance. Live
exports are bounded lexical signals, not proof of functionality.

No commit/push or changes outside this repository.
