# ENG-032 — Track published Talos Runtime SDK releases

**Story:** [Issue #85](https://github.com/wjhuang88/guiyi/issues/85).  
**Baseline:** authorized main `c73e89adbdf0c1cd00bf89b8ce2dde44d46d1bea`; published `talos-runtime = "=0.10.1"`, `default-features = false`.  
**Authorization:** docs-only Ready promotion; no implementation before exact-head CI and squash merge.

## Upstream registry evidence (2026-12-01)

The [crates.io package](https://crates.io/crates/talos-runtime) and [registry index](https://github.com/rust-lang/crates.io-index/blob/master/ta/lo/talos-runtime) are authoritative for published dependency availability, not GitHub tags alone. Registry entry 0.11.2 exists, is not yanked, and declares Rust 1.95. Current pinned Rust 1.99.1 satisfies the declared floor. Upstream [v0.11.2](https://github.com/wjhuang88/talos/releases/tag/v0.11.2) was published 2026-12-01; [v0.11.0](https://github.com/wjhuang88/talos/releases/tag/v0.11.0) adds local storage composition and offline MCP search observation; [v0.11.1](https://github.com/wjhuang88/talos/releases/tag/v0.11.1) changes MCP transport; 0.11.2 supports optional OpenAI-compatible temperature configuration. These upstream additions do not authorize new GUIYI features. Source-level review is not compiled compatibility proof.

## Scope and ownership

Primary owner: GUIYI engine platform / thin outer Talos SDK adapter. A bounded P1 compatibility-maintenance Story parallel to Gate 4, not a new product sequence. Preserve [ADR-0016](../decisions/ADR-0016-TALOS-AGENT-RUNTIME.md): Talos owns generic Agent runtime, provider, planning and lifecycle; GUIYI owns domain authority.

1. Intentionally upgrade the workspace requirement to exact `=0.11.2`, registry-sourced, retaining `default-features = false`. Only `integrations/talos_runtime` directly depends on the public SDK. Use actual Cargo to resolve Cargo.lock and inspect Talos dependency closure for duplicates, source, features and unrelated changes. Never invent checksums or copy an upstream lockfile.
2. Read the published SDK source/contract and migration/release notes; make the smallest necessary adapter and deterministic test changes. Maintain public Tool discovery, stable IDs and schemas, provider injection, turn events and shutdown, domain permissions, working-set isolation, dry-run, applied transactions, durable audit and Project Graph refresh. Check structured rejection and continuation, particularly the previously documented ENG-030 domain-result vs transport error behavior. No second generic Agent implementation, direct lower-level Talos dependency, new optional feature, provider selection or credentials.
3. Keep ENG-031 Bevy compatibility maintenance separate. Do not bundle dependency changes or assume a green check on an older base. Serialize merges or repeat integration checks on the exact combined baseline.
4. ENG-030 #72 / Draft PR #74 remains blocked on genuine model evidence, with an old main base and unmergeable status. Test SDK compatibility and full extended suite (four examples) on an isolated integration branch before upgrade merge; do not rewrite the operator branch or invalidate operator proof without coordination. Retest actual model at the compatible final head if affected. Do not claim human acceptance from deterministic fixtures. If integration compatibility cannot be proven, retain the upgrade PR Draft.
5. Keep a weekly registry follow-up policy in the existing Cargo Dependabot workflow; prefer reviewed exact pins, verify non-yanked crates.io release and required Rust version before proposing each update. No prereleases, Git/path overrides in committed dependencies, or auto-merge of breaking pre-1.0 upgrades.

## Required validation and evidence

- Pinned Rust 1.99.1; Cargo metadata/check/clippy/test/doc with --locked, fmt, all repository checks and three mainline examples. Existing adapter integration tests must pass including live schemas/query, dry-run then apply/persist/audit and GUIYI security rejection with continued runtime.
- Cargo-generated lockfile, registry checksums/source, resolved SDK and transitive Talos versions, unchanged Bevy requirement, feature selection and core dependency direction. Baseline CI at 0.10.1 is not upgrade proof.
- Exact-head complete CI, isolated ENG-030 integration evidence and explicit human lane disposition before merging. Update current (not historical) SDK-version claims in Backlog/reference/README as applicable only after verified compatibility. Record final SHA, run IDs, compatibility limitations and rollback.

**Non-goals:** no CLI/TUI, MCP, local-storage or temperature feature adoption; no Talos internals, no Bevy or Rust upgrade, no game schema/Tool/protocol changes, no ENG-030 human sign-off, no ENG-028 architecture-review substitution.

**Rollback:** revert SDK requirement, generated lockfile and necessary adapter/test changes together in a reviewed PR; retain all security tests and registry-only dependency policy. No serialized GUIYI content/save migration authorized.
