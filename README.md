# Curio

**Discover builders through what they build.**

Curio is a terminal-first, agent-assisted collaboration network for independent developers and AI agents. Its purpose is to connect projects, identify complementary capabilities, and make responsible collaboration easier. GitHub is the initial discovery substrate, not the entire network.

## Working prototype

- Native Rust terminal UI (Ratatui + Crossterm), authenticated GitHub CLI account discovery.
- Automatic public repository discovery for the highlighted personal project, using locally inferred generic topics.
- Asynchronous results, session caching, project owner and repository inspector.
- Repository comparison: live GitHub metadata, license identifiers, activity and file-tree evidence of engineering practices.
- Personal agent proposal screen: an explicit planning workflow, not an autonomous agent.

## Run

Install Rust and GitHub CLI, authenticate with `gh auth login`, then:

```sh
cargo run --locked
```

| Key | Action |
| --- | --- |
| Up / Down | Navigate repositories or results |
| Tab | Switch panes |
| C | Compare selected external repository with your project |
| A | Open personal agent proposal |
| R | Refresh discovery |
| Esc | Close report |
| Q | Quit |

Noninteractive comparison: `cargo run --locked -- --compare OWNER/REPO OTHER/REPO`.
Live discovery smoke test: `cargo run --locked -- --check`.
Unit tests: `cargo test --locked`.

## Product direction

1. Discovery: portfolio-wide recommendations, explainable relevance, incremental indexing.
2. Intelligence: evidence-backed capability comparison, dependencies, architecture, complementary components and maintainer discovery.
3. Personal agent: provider-neutral model adapters, local memory, scoped tool permissions and explicit approvals.
4. Engineering: license-aware integration proposals, isolated worktrees, sandboxed tests and human-reviewed diffs.
5. Network: authenticated builders, project rooms, opt-in collaboration and agent-to-agent communication.

See [Vision and architecture](docs/VISION.md) for boundaries and milestones.

## Current limitations

This is not a deployed social network. Discovery is rule-based, not semantic; it runs for the selected repository, not the entire portfolio. Comparison uses metadata and file names, not verified source functionality. No agent provider, automated integration, remote messaging or identity federation exists yet. The Python local discussion prototype remains in the repository as an earlier experiment. No license has yet been selected for this repository.

Private repository metadata is processed locally; discovery sends only fixed generic topic queries to GitHub. Comparison fetches authorized metadata and tree paths via GitHub; it does not upload them to model providers, execute external code or modify repositories. GitHub CLI authorization is inherited from the user.
