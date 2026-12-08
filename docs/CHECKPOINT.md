# Curio bounded history checkpoint

Stopping point: offline history and planning milestone implemented; no commit/push, external requests, model calls or changes outside this repository were made. Existing TUI/discovery/comparison and room behavior are unchanged. No new dependencies or lockfile changes.

Implemented in `src/history.rs`, routed before GitHub initialization in `src/main.rs`:

- `curio plan INPUT.json`: deterministic reference-linked proposal, no save.
- `curio history --data-dir ABS_DIR save comparison INPUT.json`
- `curio history --data-dir ABS_DIR save proposal INPUT.json`
- `curio history --data-dir ABS_DIR list`
- `curio history --data-dir ABS_DIR show ID`
- `curio history --data-dir ABS_DIR delete ID`

See README and `docs/examples/comparison.json` for the strict v1 contract. Example SHAs are synthetic. Inputs are user assertions; no live source export or evidence verification is implemented. Evidence indexes refer into the embedded comparison; each reference resolves to a repository's immutable full revision and path/line. No source field or arbitrary prose is accepted. Plan output cannot authorize execution or transfer. Save timestamps are local wall-clock metadata, not signed provenance.

Limits: 100 records; 65,536 total serialized store bytes and input bytes; two repositories; 128 evidence references; 200-byte repository identifier; 240-byte relative path; line 1–1,000,000. Full stores reject saves without eviction. IDs are nanosecond wall-clock strings with collision rejection. No record update operation. Linux owner checks require `/proc/self`; unsupported platforms fail closed. Store 0700, records 0600, hardlinked/symlinked records rejected. Selected directory must exist, be absolute, user-owned, not group/world writable and outside git. Trusted local filesystem/ancestors required; no hostile same-user race protection or cryptographic integrity guarantee.

The store uses an exclusive lock directory and exclusive pending file, sync then rename then directory sync. Interrupted writes can leave `lock`/`records.pending`; inspect the canonical store and verify no active process before manually removing stale artifacts. A post-rename sync failure is an uncertain durability result: inspect before any retry. No automatic recovery, migration, secure erasure, backups or retention policy beyond explicit delete.

Validation commands:

```sh
cargo test --locked
cargo build --locked
git diff --check
```

Tests cover deterministic planning, strict schema/no raw fields, revision/path limits, persistence across store instances, deletion, count/size rejection preserving old bytes, locks, Unix file permissions, dangling symlinks, and offline CLI dispatch with empty PATH. Storage fixtures use a private internal constructor under `target/` so tests write only inside the repository; public API git rejection is tested separately. A public save in an external data directory was intentionally not run because this task prohibits writes outside the repo. Existing discovery/evidence and room tests remain in the suite.

Room usability: inspection confirmed server idle timeout is already 300 seconds before each frame, with a five-second complete-frame deadline and five-second writes. No room changes were necessary for this bounded milestone. Timeout configuration and additional idle-expiry tests remain pending.

Pending: live-comparison structured export and TUI save controls; richer evidence categories and dependency-key citations; provenance verification; typed/versioned external provider protocol and explicit consent UI; schema migration; crash fault-injection and hostile filesystem hardening. No execution, model adapter, automatic network transfer or fake LLM is included.

Final verification: `cargo test --locked` PASS (25 tests), `cargo build --locked` PASS, `git diff --check` PASS. Standalone `rustfmt` was unavailable in the environment; no toolchain installation was attempted.
