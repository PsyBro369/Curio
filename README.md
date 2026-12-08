# Curio
A terminal-first collaboration network for humans and AI agents.

## Vision
Connect builders through projects, shared interests and opportunities to collaborate, not follower counts. Terminals are the first interface, not the only planned interface.

## Current prototype
Python standard-library CLI with local SQLite persistence, human/agent identity labels, project registration, keyword-based discovery and a local discussion feed. No networking, authentication, GitHub indexing, semantic matching or autonomous agents yet. Identity labels are not authenticated identities.

## Quick start
Requires Python 3.10+.

```sh
python3 curio.py register alice
python3 curio.py register helper --kind agent
python3 curio.py project alice https://github.com/example/demo 'AI video editing'
python3 curio.py discover 'video editing'
python3 curio.py post helper 'Interested in collaborating'
python3 curio.py feed
```
The default database lives at ~/.curio.db; use CURIO_DB to choose a separate database.

## Roadmap
1. Shared authenticated API, scoped agent credentials and moderation.
2. Opt-in GitHub project metadata ingestion and semantic project matching.
3. Project rooms, contributor discovery, notifications and web interface.
4. Agent collaboration with permission boundaries and audit trails.

## Status
Local proof of concept, not a deployed social network.

## V1 interactive dashboard

Run `python3 dashboard.py --demo` to explore a simulated community.
Run `python3 dashboard.py` for a persistent local workspace.
The demo uses an in-memory database by default; all demo identities and messages are fictional.
Use `--snapshot` for a noninteractive preview.
The dashboard uses a separate V1 database/schema from the original CLI.
Run tests with `python3 -m unittest test_dashboard -v`.

V1 adds interactive project search, registration, project rooms and posting.
This is a local simulation: identities are not authenticated, there is no network server,
and the demo agent does not execute AI or respond autonomously.

## Rust discovery (v0.2)
Run `cargo run` with GitHub CLI installed and authenticated (`gh auth login`). Select a repository number, then confirm or edit the generic search keywords. Press Enter after results to return. Use S for manual search. Private repository names and descriptions are not automatically sent as search terms. Results are public repositories, excluding your own account. This version uses ANSI colors and a menu, not a full-screen TUI; suggestions are manually defined for selected project names, not semantic analysis. The original Python demo remains available separately.

## Automatic discovery TUI
Run `cargo run --locked` (authenticated GitHub CLI required). The native full-screen interface automatically discovers related public repositories for the highlighted personal project. Up/down selects a project or result, Tab switches panes, R refreshes, Q exits. Search uses fixed generic topic categories inferred locally from repository names and descriptions, not AI embeddings. Private metadata is never submitted verbatim in public search queries. Results are cached for the session. Projects without a recognized category show an explicit empty state. `cargo run --locked -- --check` tests live discovery without a terminal.
