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
