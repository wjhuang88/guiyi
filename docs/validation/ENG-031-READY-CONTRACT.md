# ENG-031 — Coordinated Bevy 0.20.1 compatibility and release tracking

**Story:** [Issue #83](https://github.com/wjhuang88/guiyi/issues/83)  
**Baseline:** main `d9a919bb9d9e1e20eb050fef726072a0815f4c15`; CI run 383 passed.  
**Authorization:** docs-only Ready promotion; implementation starts only after full exact-head CI and squash merge.

## Scope and rationale

User-requested dependency follow-up. Primary owner: GUIYI engine platform / Bevy runtime compatibility. This protects the Agent-first headless/runtime path and is a bounded P1 maintenance Story, not a new product capability or replacement for ENG-030.

As reviewed 2026-11-30, workspace `bevy_app` and `bevy_ecs` request 0.19 and Cargo.lock resolves all ten Bevy family packages to 0.19.1. Upstream [releases](https://github.com/bevyengine/bevy/releases) list 0.20.1 as latest stable (0.20 released October 8, 2026; 0.20.1 released October 28). Follow the [0.19→0.20 migration guide](https://bevy.org/learn/migration-guides/0-19-to-0-20/) and [tagged upstream manifests](https://github.com/bevyengine/bevy/tree/v0.20.1). The root Bevy 0.20.1 manifest specifies Rust 1.97.1, bevy_ecs 1.95.0; GUIYI already pins Rust 1.99.1. This is a source-level compatibility check, not proof of Cargo resolution or successful build.

Existing Dependabot PRs [#47](https://github.com/wjhuang88/guiyi/pull/47) and [#49](https://github.com/wjhuang88/guiyi/pull/49) target 0.20.0 separately, with outdated bases and current unmergeable state. Do not merge them individually. Keep them as historical intake until a verified replacement is ready.

## Deliverables and non-goals

1. Upgrade workspace `bevy_app` and `bevy_ecs` together to a requirement selecting at least 0.20.1 within 0.20.x; resolve the lockfile through actual Cargo, verifying all Bevy family packages are coherent and no unwanted 0.19/0.20 duplication exists. Preserve existing default-features=false and feature selection.
2. Apply only necessary API migration to runtime, toolkit and executable/test call sites. Preserve Stage-owned entities, load/unload, artifact integrity and headless output contracts. No schema/Tool IDs or authoring semantics changes; any incompatibility that requires semantic changes must be scoped separately.
3. Review and group the existing weekly Cargo Dependabot updates for the Bevy package family (same ecosystem/version line); do not add duplicate Dependabot services or auto-merge pre-1.0 minor updates. Record stable patch vs potentially breaking minor policy. No prerelease or Git main dependency.
4. Verify ENG-030 / PR #74 remains separately blocked on genuine model evidence. Its base predates ENG-019/027/028 authorization and GitHub reports it unmergeable. Before merging this upgrade, document a compatible integration strategy and test the ENG-030 four-example suite against the updated baseline using an isolated integration branch if necessary; coordinate any changes to the operator branch, never silently invalidate or replace real-model acceptance. If this cannot be done, retain upgrade PR Draft.
5. Document exact resolved versions, upstream migration references, actual code changes, lockfile diff, full exact-head CI and rollback in ENG-031 validation.

**Non-goals:** no Rust/Talos upgrade, unrelated dependency churn, visual Editor, renderer/window features, changes to core domain ownership, new schema/Tool/protocol IDs, content or save migration. No code work on ENG-018/024/025/026 or alteration of ENG-028 review gate. No auto-merge.

## Acceptance gates

- `cargo metadata --locked --format-version 1` and full pinned existing CI: fmt/check/strict clippy/workspace tests/doc, repository architecture/docs/validation/static/reproducibility checks, all three mainline executable examples.
- Existing runtime artifact type/version/hash/invalid-object atomic rejection, Stage load/unload repetition, and CLI/Preview subprocess tests pass; tactical runtime and semantic authoring regressions pass. Verify no extra Bevy major/minor family, no unrelated Talos version or toolchain change.
- Actual Cargo-generated lockfile, not handcrafted checksums; capture exact resolution and CI evidence. A passing baseline 0.19 run does not count as 0.20 proof.
- Explicit integration disposition for ENG-030; actual operator real-model review is a distinct gate and cannot be replaced by this compatibility test.
- Final exact-head full CI and clean diff before squash merge. No Done claim while blockers remain.

## Compatibility / rollback / maintenance

Read AGENTS, direction governance, development/quality/release SOPs, ADR-0002/0003/0013/0016, runtime artifact contract and ENG-017/019/027 evidence. Maintain existing inward dependency direction and no persistent ECS Entity IDs. Roll back Bevy requirements, Cargo-generated lockfile and related API adjustments as one reviewed unit; do not weaken the pinned/locked CI gate. Review future upstream stable releases through Dependabot and coordinated maintenance Stories, rather than opportunistically upgrading during an active feature Story.
