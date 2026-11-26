# Design: Update OpenAPI Specs + Models (2026-11-26)

## Intent / Why
The repo checks NEXON's MapleStory OpenAPI specs for updates weekly via CI
(`update-openapi.yml`); upstream publishes are irregular (last reflected commit:
`c5d32c5`, 2026-11-23). Keep the checked-in specs and the Rust models/tests that
consume them in sync with the live API so downstream language bindings stay correct.

## Goals
- Fetch the current live specs via the established script (`scripts/update_openapi_specs.py`).
- Reflect any resulting schema changes in `maplestory-openapi/src/models/*`,
  tests, and examples as needed.
- Pass all AGENTS.md quality gates with 0 errors / 0 warnings.
- Commit with a Conventional Commit message and push to `origin/main` immediately.

## Non-goals
- No dependency upgrades (`cargo update`) — out of scope for this request.
- No redesign of the spec update workflow or script unless it is broken.
- No changes to language bindings beyond what schema changes require.

## Constraints
- Working tree must be clean at the end; local branch synchronized with remote.
- Mandatory gates before commit:
  1. `cargo check --workspace --all-targets --all-features`
  2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  3. `cargo test --workspace --all-features`

## Approaches
1. **Spec only** — run the updater, commit changed files. Fast, but leaves Rust
   models stale if the API added/changed fields (the exact problem the user
   asked to avoid).
2. **Spec + models/binding surface (chosen)** — run the updater, diff the YAML
   schemas against current models, apply minimal model/test/example changes,
   run all gates, commit and push. More work, but keeps the crate consistent.

## Decisions (builder's calls)
- Use the existing `scripts/update_openapi_specs.py` rather than a new fetcher.
- Only change model code where the live spec actually shows a schema delta;
  no speculative refactors.
- Commit message: `chore(openapi): ...` if only specs/metadata changed;
  `feat(openapi): ...` if models/tests changed.
- Run the spec updater once; if it reports "all up to date", stop (no changes
  to commit) and report that fact rather than introducing no-op changes.

## What's left to the builder
- Execute the update, inspect the diff, apply model changes, verify, commit, push.
