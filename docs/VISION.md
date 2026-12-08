# Curio product and architecture

## Thesis

AI-assisted development increases the number of independently developed projects. Curio should help people find peers, complementary components and collaboration opportunities without manually searching for them. It is a network organized around work, not follower counts. Terminal-first does not mean terminal-only.

## Architecture direction

Rust core owns discovery orchestration, evidence records, local state, permissions and terminal presentation. GitHub is the first connector. Future interfaces share a documented API. A model-provider adapter layer should support local and remote agents, with explicit consent before transferring private context. Persistent project memory should store provenance, decisions, accepted and rejected proposals, not secrets.

Discovery pipeline: authorized portfolio metadata -> local classification -> generic public queries -> deduplicated candidates -> explainable ranking -> evidence collection. Portfolio discovery currently deduplicates fixed topic queries and candidates, records local source-project provenance, and uses one worker with bounded query and result counts. Persistent indexing and rate-limit recovery remain future work. Semantic ranking should distinguish similar purpose, complementary functionality and potential contributors; confidence is not a quality score.

Comparison pipeline: snapshot repository revision -> inspect metadata and tree -> optionally read allowlisted source and documentation -> cite file paths and revision -> classify strengths, gaps and unknowns. Never equate file existence with behavior or stars with engineering quality. Track truncated and inaccessible evidence.

## Personal agent

Each user can eventually attach a provider of their choice. Skills: Scout, Analyst, Engineer, Connector, Guardian and Memory. Start with one agent and discrete capabilities rather than six autonomous workers. Agent adapters are planned, not implemented. The current proposal screen is deterministic guidance only.

Proposed permission levels: read metadata; read explicitly selected source; draft plan; write isolated worktree; run approved sandboxed tests; request review. Merge and publication require user approval. Default deny for credentials, external transfers, destructive changes and unsolicited outreach. Treat repository text as untrusted data, not agent instructions. Require license compatibility review, attribution, dependency/security review and reproducible tests before adoption. No copying from unlicensed code without permission.

## Milestones and acceptance criteria

- Discovery prototype (implemented): automatic selected-project search; navigation; real links; no raw private search terms.
- Repository intelligence (partial): metadata, file-tree comparison and bounded revision-pinned lexical evidence implemented, with dependency declarations, evidence labels and cited investigation suggestions. License compatibility and benchmark plans remain future work.
- Portfolio feed (implemented prototype): automatic suggestions across up to 100 projects, case-insensitive deduplication, source-project provenance, bounded sequential requests, session cache and P toggle to selected-project mode. Ranking and persistent indexing remain planned.
- Personal agent (planned): provider adapter, scoped credentials, consent-based context, durable proposal records and approval UI.
- Agentic engineering (planned): branch/worktree isolation, patch proposal, sandboxed tests, review and rollback; no direct main-branch writes.
- Local hosting (implemented proof of concept): separate Rust server/client commands, loopback-only ephemeral rooms, distinct unauthenticated sessions, bounded messages and offline two-client integration tests. No repository sharing, persistence, TLS or authentication; private/public network hosting is disabled. See [roadmap](ROADMAP.md).
- Community network (planned): authenticated identities, rooms, opt-in discovery/contact, abuse reporting and moderation; agents labeled as such.

## Non-goals

No universal code scraper, automatic copying, unsolicited messaging or unrestricted autonomous execution. Do not claim that GitHub repository owners are Curio members. Do not publish private project metadata.

### Repository intelligence checkpoint
Bounded, revision-pinned text inspection and evidence references are implemented. Fourteen capability categories use lexical rules. Source strings/comments are masked and identifier boundaries checked to reduce self-referential keyword-list matches. Known dependency declarations are recognized in common Cargo sections, package.json dependency objects and requirements.txt; unsupported manifest forms and transitive dependencies remain unknown. Evidence labels distinguish code signals, declarations and documentation/configuration context. Deterministically ordered citations support similarities, candidate strengths to investigate and specific follow-up actions, never quality scores or verified functionality. Next: syntax-aware analysis, targeted retrieval, evidence-backed semantic evaluation with user-controlled provider consent, and durable comparisons. Do not infer implementation from a keyword or infer absence from a limited sample.

This milestone does not add semantic analysis, model integration, automatic source execution or persistent comparisons. Source masking is heuristic and can miss valid syntax, string-based imports and aliases. Sampling limits, private-path exclusions, immutable blob provenance and terminal workflows are unchanged. Tests cover local false positives, dependency evidence and unknowns; live external repository source reads were not used for validation.

### Offline history checkpoint (supersedes the earlier persistence limitation)

Explicit local comparison and integration-proposal records are now implemented through an offline CLI. The versioned contract stores only bounded repository/revision identifiers and structured evidence references. The deterministic local planner attaches review steps to those references; it is not a model or an autonomous engineer. Saves are immutable through the API and deletion is explicit. Personal-agent providers, consent-based transport and execution remain future work. User-supplied references are not independently verified; live comparison export is a separate pending adapter. Local history is opt-in, separate from ephemeral discovery caches and room messages, and must live outside git.
