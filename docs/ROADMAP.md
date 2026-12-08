# Curio roadmap

Checked items describe implemented prototypes, not production readiness.

- [x] Rust discovery TUI and portfolio provenance.
- [x] Bounded revision-pinned lexical repository comparison.
- [x] Deterministic personal-agent proposal screen (no AI agent).
- [x] Separate local hosting module and `serve` / `client` CLI commands.
- [x] Loopback-only TCP; IPv4 and IPv6 loopback accepted, other addresses rejected.
- [x] Ephemeral session IDs, explicit project-room join, send and read between clients.
- [x] Bounded frames, messages, sessions and inboxes; terminal-safe output.
- [x] Offline integration tests with ephemeral ports and two clients.
- [ ] Authenticated identities and room authorization.
- [ ] Transport security and explicit opt-in private-network hosting. Neither is implemented; non-loopback bind/connect fails closed.
- [ ] Public networking, federation, moderation and abuse controls.
- [ ] Durable messages, reconnect/resume and persistent project memory.
- [ ] Semantic comparison and consent-based model-provider adapters.
- [ ] Actual personal AI agents and agent-to-agent communication.
- [ ] Isolated engineering worktrees, sandboxed execution and human-reviewed integration.

## Local protocol and boundaries

The Rust standard library implements TCP framing: a four-byte unsigned big-endian byte length, followed by UTF-8. Maximum frame: 8192 bytes. Server greeting: `SESSION <id>`. Requests: `JOIN <room>`, `SEND <message>`, `READ`, `QUIT`. Responses: `OK ...`, `ERR ...`, `MESSAGE <sender-id> <text>`, `EMPTY`, `BYE`. One response per request; `READ` removes one queued message. Sender also receives its own message. IDs are server-assigned, unique within one server run, and **not authenticated identities**.

Rooms are manually supplied public labels (1–64 ASCII letters/digits/hyphens/underscores), not repository paths or access controls. Join replaces room membership and clears that session's inbox. No history is replayed. Messages are 1–1024 UTF-8 bytes with control characters rejected. Terminal output escapes all non-printable/non-ASCII characters, including Unicode direction controls. Terminal stdin lines and remote frames are bounded before parsing. No shell commands or repository operations are performed.

At most 16 clients, 32 queued messages per client, and one room per client. Full inboxes reject the entire send without partial delivery; clients must read or disconnect. Excess connections are closed. Idle sessions expire after five minutes. Once the first frame byte arrives, the rest must arrive within five seconds; writes also have a five-second timeout. Malformed/oversized frames disconnect the session. There is no automatic retry. Ctrl-C stops the CLI server; all state is memory-only and lost on restart.

Loopback is a local trust boundary, not authentication: other local processes/users can join known rooms and read messages sent while joined. Do not send secrets or private repository context. No credentials, message bodies or room names are logged by the server. The client prints messages only in its terminal. No repository discovery, file sharing, model access or external requests happen in these commands. Existing discovery/comparison remain separate and retain their documented GitHub behavior.

## Offline history milestone

- [x] Explicit save/list/show/delete under a user-selected external data directory.
- [x] Strict reference-only comparison schema; immutable full revision identifiers and save metadata.
- [x] Bounded atomic local storage with restrictive Unix permissions and explicit deletion.
- [x] Provider-neutral planning-only contract and deterministic evidence-linked proposal records.
- [x] Offline contract, storage, bounds, permissions and CLI routing tests.
- [x] Explicit CLI live comparison export to strict history schema, full revisions, validated reference mapping and exclusive private local files.
- [x] Deterministic planning from saved comparison/proposal records, with separate approval boundaries.
- [ ] TUI save/review integration.
- [ ] Verified provenance, schema migration, richer decision revisions.

Durable comparison/proposal history does not add durable room messages or execution. The existing five-minute room idle deadline and five-second frame/write limits remain unchanged.

## Explicit local provider milestone

- [x] CLI-only Ollama status/model listing and explicit model selection.
- [x] Per-invocation consent, strict saved-evidence input, loopback literal HTTP only.
- [x] Bounded standard-library transport with a total deadline; no redirects/retries/proxies.
- [x] Untrusted advisory output only; offline planner preserved, no execution or persistence.
- [x] Fake-provider wire, failure, consent and CLI tests; no new dependencies.
- [ ] Real local Ollama compatibility verification (not run; requires explicit authorization).
- [ ] TUI provider consent/review integration and richer evidence coverage/context budgeting.

Provider limits and invocation examples are in README. No remote provider,
credential integration, automatic model call or approved-action conversion exists.
