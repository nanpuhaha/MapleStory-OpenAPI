# OpenAPI Spec + Model Update Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Bring checked-in NEXON MapleStory OpenAPI specs and the Rust models/tests that consume them up to date with the live API.

**Architecture:** Run the established Python updater to fetch live specs into `openapi/`, diff the YAML schemas against current Rust models, apply only the model/test/example deltas the live spec requires, then pass all three AGENTS.md quality gates and commit/push. No new tooling is introduced.

**Tech Stack:** Python 3.11 (updater script), Rust workspace (cargo check/clippy/test), NEXON OpenAPI static YAML specs.

**Spec:** `docs/superpowers/specs/2026-11-26-openapi-spec-and-model-update-design.md`

## Global Constraints
- Mandatory gates before commit, all with 0 errors and 0 warnings:
  - `cargo check --workspace --all-targets --all-features`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `cargo test --workspace --all-features`
- Every completed task must be committed with a descriptive Conventional Commit message and pushed immediately (`git push origin <current-branch>`; on `main` this is `git push origin main`).
- Working tree must be clean at the end; local branch fully synchronized with `origin/main`.
- Do not run `cargo update`; dependency upgrades are out of scope.
- Only change model code where the live spec shows an actual schema delta; no speculative refactors.

## Review Focus
- If the updater reports "all up to date": expected behavior is to make no changes and report that fact — not to manufacture a no-op commit.
- A spec filename prefix change (e.g. `14_ko_script...` timestamp) must remove the old file and keep exactly one active YAML per prefix. Test: after running updater, `Get-ChildItem openapi/*.yaml | Group-Object { $_.Name.Split('_')[0] }` shows one file per prefix.
- New required fields in a response schema would break existing deserialization tests. Test: the added/updated fixtures in `maplestory-openapi/tests/deserialization_tests.rs` deserialize successfully after model changes.
- Optional new fields must not break older payloads lacking them. Test: existing fixtures in `deserialization_tests.rs` still pass unchanged.
- Language bindings (Python/Node/etc.) consume the Rust core; if a model field changes type or name, bindings may drift. Test: `cargo check --workspace --all-targets --all-features` covers all workspace crates including binding crates.

---

### Task 1: Fetch and commit live OpenAPI specs

**Files:**
- Modify: `openapi/maplestory.json`
- Modify/Delete/Create: `openapi/*_ko_script*.yaml` (whatever the live site returns)
- Test: `git status`, `git diff --stat`

- [ ] **Step 1: Record pre-update state**

Run: `git status --short --branch` and `git rev-parse HEAD`.
Expected: clean tree on `main`, output is the current HEAD hash.
Run: `Get-ChildItem openapi/*.yaml | Select-Object -ExpandProperty Name`.
Expected: list of current spec files (baseline for prefix check).

- [ ] **Step 2: Run the established updater**

Run: `python scripts/update_openapi_specs.py`
Expected: script logs either "OpenAPI specs updated successfully with changes." or "All OpenAPI specs are already up to date." (no errors).

- [ ] **Step 3: Inspect the diff**

Run: `git status --short` and `git diff -- openapi/maplestory.json` and `git diff --stat -- openapi/`.
Expected: identify exactly which files changed and whether YAML schemas were added/changed. Note: the metadata JSON may contain garbled Korean text in terminal output due to console encoding — that is display-only, not file corruption.

- [ ] **Step 4: Validate spec file prefixes**

Run: `Get-ChildItem openapi/*.yaml | Group-Object { $_.Name.Split('_')[0] } | Select-Object Name, Count`.
Expected: each prefix has Count = 1. If not, investigate before committing.

- [ ] **Step 5: Decide whether to continue**

If Step 2 reported "already up to date" AND `git status` is clean: stop here, report no changes needed, do not commit, and skip remaining tasks.
Otherwise continue.

- [ ] **Step 6: Commit and push spec changes**

Run:
```bash
git add openapi/
git commit -m "chore(openapi): update MapleStory OpenAPI specifications"
git push origin <current-branch>
```
Expected: commit created, push succeeds, `git status --short --branch` shows `## <branch>...origin/<branch>`.

### Task 2: Reflect schema changes in Rust models and tests

**Files:**
- Modify: `maplestory-openapi/src/models/*.rs` (only files whose schema changed, determined in Task 1 Step 3)
- Modify: `maplestory-openapi/tests/deserialization_tests.rs`
- Modify: `maplestory-openapi/examples/*.rs` (only if a changed field is exercised there)

**Interfaces:**
- Consumes: updated YAML schemas in `openapi/` from Task 1 and the existing serde model structs.
- Produces: updated model structs that deserialize the new payload shape; tests proving both new and old payload shapes work.

- [ ] **Step 1: Identify schema deltas**

For each changed YAML from Task 1, diff against the previous version using `git diff HEAD~1 -- openapi/<file>` (or `git show HEAD:openapi/<file>` if the file was renamed). List added/removed/renamed properties and their types.
Expected: a concrete list of field-level changes, or a confirmed "no schema delta" result.

- [ ] **Step 2: Write/adjust a failing test for each new field**

In `maplestory-openapi/tests/deserialization_tests.rs`, add a fixture containing the new field(s) and assert the deserialized model exposes the expected value/type. Use the exact field names and JSON types from the YAML.
Expected: test compiles or fails because the model lacks the field — confirming the delta is real.

- [ ] **Step 3: Implement the minimal model change**

In the corresponding `maplestory-openapi/src/models/<domain>.rs`, add the new field with the serde attribute matching the YAML (e.g. `#[serde(rename = "...")]`), correct Rust type (`Option<T>` for optional fields), and `Default` where the struct requires it.
Expected: the test from Step 2 compiles.

- [ ] **Step 4: Run the failing test to verify it passes**

Run: `cargo test --workspace --all-features deserialization_tests`
Rationale: `deserialization_tests` is the integration-test target name for
`maplestory-openapi/tests/deserialization_tests.rs`; it is unique across the
workspace, so the filter selects only that binary.
Expected: PASS, including all pre-existing fixtures (backward compatibility).

- [ ] **Step 5: Skip condition**

If Task 2 Step 1 found no schema delta: do not modify any Rust files. Report "models already in sync" and skip to Task 3 Step 1 without committing model changes.

- [ ] **Step 6: Commit and push model changes**

Run:
```bash
git add maplestory-openapi/src/models/ maplestory-openapi/tests/ maplestory-openapi/examples/
git commit -m "feat(openapi): update models for latest API schema"
git push origin <current-branch>
```
Expected: commit created, push succeeds.

### Task 3: Run quality gates and finalize

**Files:** none (verification only)

- [ ] **Step 1: Run cargo check**

Run: `cargo check --workspace --all-targets --all-features`
Expected: exit code 0, 0 errors, 0 warnings.

- [ ] **Step 2: Run cargo clippy**

Run: `cargo clippy --workspace --all-targets --all-features -- -D warnings`
Expected: exit code 0, 0 warnings (warnings are errors due to `-D warnings`).

- [ ] **Step 3: Run cargo test**

Run: `cargo test --workspace --all-features`
Expected: exit code 0, all tests pass.

- [ ] **Step 4: Verify clean and synchronized tree**

Run: `git status --short --branch` and `git log origin/main..HEAD --oneline`.
Expected: clean working tree (`## main...origin/main` with no staged/unstaged files), empty log range (no unpushed commits).

- [ ] **Step 5: Final report**

Report to the user: what spec files changed, what model changes were made (or that none were needed), gate results, and the commit hash(es) pushed.
