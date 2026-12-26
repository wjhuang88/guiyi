# Product backlog

This is the only executable requirement list.

GitHub Issue status was last reconciled on 2026-11-14. GitHub `OPEN` means an Issue is unresolved; the `Status` field below remains the implementation authorization.

## Current direction and ownership

The current product proof is a real Talos-driven workflow over GUIYI's game-development capabilities.

Product-surface goal: GUIYI is Agent-first rather than editor-first. The Agent interaction layer is the primary development and authoring surface and is intended to occupy the role a traditional game-engine Editor normally occupies in the development flow. Project understanding, semantic content edits, dry-run/diff review, diagnostics, validation, build, preview, and repair must be possible through machine-facing capabilities without requiring a GUI-only authoring gesture. A visual Editor is a secondary human client for review, inspection, debugging, visualization, approval, rollback, and exceptional intervention; it consumes the same Commands, Queries, transactions, diagnostics, and project truth rather than owning a second authoring model.

Ownership rule:

- Talos: model/provider, conversation/turn lifecycle, planning, context, generic memory/Skills, Tool-choice policy, retry and stopping.
- GUIYI engine: game/project semantics, Tool catalog, Queries, Commands, access scope, transactions, diagnostics, validation, build, artifacts, preview and Bevy runtime.
- Tactical RPG toolkit: reusable tactical-domain semantics and intent Tools.
- Game repositories: game-specific mechanics, content and progression.
- Human UI: a client of the same GUIYI machine-facing APIs, not a second authoring truth.

First-party AI dependency rule:

- use the published crates.io `talos-runtime` SDK as the default and only direct Talos dependency;
- the currently approved and integrated SDK line is `0.11.2` (ENG-032);
- resolve through committed `Cargo.lock` and treat pre-1.0 Talos minor-version changes as explicit compatibility work;
- do not commit a Git dependency on Talos `main` or direct dependencies on Talos implementation crates merely for convenience;
- expose GUIYI's live capabilities as Talos `AgentTool` adapters through the public `RuntimeBuilder` surface.

Current primary sequence:

```text
ENG-030 Talos-driven playable-slice demo
    ↓
ENG-024 human review workbench
```

ENG-014 established the accepted Talos Runtime SDK baseline, ENG-012 established the incremental semantic Project Graph baseline, ENG-013 established semantic Stage object move/remove authoring, ENG-020 established deterministic Stage navigation/reachability, ENG-021 established Agent-first Encounter composition through additive content, compilation, validation, semantic references, and typed Commands; ENG-022 established schema-backed tactical rule discovery/validation and Agent-first Dialogue graph authoring/compilation; ENG-023 established bounded intent-level Stage repair by composing existing semantic Commands under one reviewable transaction. A different primary sequence requires an explicit Backlog/change-control decision. Parallel governance, security, quality, or reproducibility work is allowed when it protects this path without replacing the primary product outcome.

## Done — Direction convergence

### ENG-029 Converge GUIYI AI boundary on Talos and add product-direction governance

- Type: Architecture / Governance
- Priority: P0
- Status: Done
- GitHub: [#50](https://github.com/wjhuang88/guiyi/issues/50) — completed by PR #51
- Goal: make Talos the canonical first-party AI agent runtime, make `talos-runtime` the supported SDK dependency boundary, keep GUIYI authoritative for game-domain execution, and prevent a second generic Agent framework from growing inside GUIYI.
- Gate: ADR/reference/roadmap/backlog/SOP agree on ownership and registry-first SDK use; current generic loop/session overlap is explicitly transitional; ENG-014 owns the implementation migration.
- Architecture: `docs/decisions/ADR-0016-TALOS-AGENT-RUNTIME.md`.
- Evidence: `docs/validation/ENG-029.md`; PR #51 clean-head CI passed before merge.
- Non-goal: no Rust implementation or public API break in ENG-029.

## Done — Iteration 001

### ENG-001 Initialize independent workspace

- Status: Done
- Gate: workspace manifests and crate skeletons exist.

### ENG-002 Establish governance documents

- Status: Done
- Gate: reference, backlog, iteration, ADR, roadmap, SOP, template, proposal, and archive directories exist.

### ENG-003 Establish AI-native architecture

- Status: Done
- Gate: command, query, protocol, agent tools, and agent host crates provide executable foundations.
- Evidence: compiler-backed acceptance is recorded in `docs/iterations/iteration-001/VALIDATION.md`.

### ENG-004 Establish Stage vertical skeleton

- Status: Done
- Gate: Stage document compiles and loads/unloads through Bevy ECS with lifecycle tests.
- Evidence: compiler-backed acceptance is recorded in `docs/iterations/iteration-001/VALIDATION.md`.

### ENG-005 Establish CLI, preview, and JSONL workbench

- Status: Done
- Gate: source implementations, CLI, preview, Workbench, and examples pass the configured CI gates.
- Evidence: compiler-backed acceptance is recorded in `docs/iterations/iteration-001/VALIDATION.md`.

### ENG-006 Establish real Cargo/CI acceptance baseline and correct Iteration 001 status

- Type: Quality
- Priority: P0
- Status: Done
- GitHub: [#5](https://github.com/wjhuang88/guiyi/issues/5) — completed by PR #20
- Goal: run the complete Rust gate suite, repair all failures, commit reproducibility evidence, and make Iteration 001 status match executed validation.
- Gate: configured `rust` and `repository-gates` CI jobs pass; validation records exact results and `Cargo.lock` is committed.
- Evidence: CI run `30552961077` (run number 32) passed on 2026-07-30.

## Done — Immediate safety

### ENG-007 Sandbox all project paths and prevent filesystem escape

- Type: Security
- Priority: P0
- Status: Done
- GitHub: [#6](https://github.com/wjhuang88/guiyi/issues/6) — completed by PR #21
- Goal: route project reads and mutations through one validated project-relative filesystem boundary.
- Gate: absolute paths, parent traversal, platform prefixes, and symlink escapes are rejected with stable structured diagnostics, and adversarial tests prove external files remain unchanged.
- Evidence: `docs/validation/ENG-007.md`; CI run `30554258905` (run number 40) passed on 2026-07-30.

### ENG-008 Enforce AgentSession at every tool entry point

- Type: Security
- Priority: P0
- Status: Done
- GitHub: [#7](https://github.com/wjhuang88/guiyi/issues/7) — completed by PR #22
- Goal: enforce permissions, working sets, budgets, action history, and deterministic session status through one session-aware executor used by every client.
- Gate: JSONL Workbench, embedded Agent Host loops, and future clients cannot bypass permission, working-set, budget, status, or audit enforcement.
- Evidence: `docs/validation/ENG-008.md`; CI run `30556104345` (run number 50) passed on 2026-07-30.
- Direction note: ADR-0016 preserves the domain-security guarantees while ENG-014 owns migration of overlapping generic Agent lifecycle behavior to Talos.

### ENG-009 Return structured JSONL tool errors without terminating the Workbench

- Type: Protocol
- Priority: P0
- Status: Done
- GitHub: [#8](https://github.com/wjhuang88/guiyi/issues/8) — completed by PR #23
- Goal: return one structured result for every non-empty input line and keep the Workbench alive after recoverable protocol and tool errors.
- Gate: unknown tools, invalid input, permission denial, and validation failures preserve the call ID where parseable, emit stable error codes, keep stdout JSONL-only, and do not stop subsequent calls; host infrastructure failures still exit non-zero.
- Evidence: `docs/validation/ENG-009.md`; CI run `30557194781` (run number 61) passed on 2026-07-30.

### ENG-011 Add crash-safe ProjectStorage and a persistent transaction journal

- Type: Persistence
- Priority: P0
- Status: Done
- GitHub: [#10](https://github.com/wjhuang88/guiyi/issues/10) — completed by PR #25
- Goal: provide a single crash-safe project persistence layer for documents, manifests, autosaves, transaction snapshots, and audit history.
- Gate: failure-injection tests prove atomic multi-file commits, idempotent recovery, durable audit history, and preservation of the last known-good project state.
- Evidence: `docs/validation/ENG-011.md`; CI run `30559656903` (run number 98) passed on 2026-07-30.

### ENG-015 Reject command/query Tool ID collisions

- Type: Protocol
- Priority: P0
- Status: Done
- GitHub: [#11](https://github.com/wjhuang88/guiyi/issues/11) — completed by PR #26
- Goal: guarantee that every discoverable Tool ID maps to exactly one executable capability across command and query registries.
- Gate: duplicate IDs within or across registries fail catalog construction with a stable structured error, while unique catalogs remain deterministic.
- Evidence: `docs/validation/ENG-015.md`; CI run `30560400169` (run number 105) passed on 2026-07-30.

### ENG-016 Make BuildPipeline strict about validation and compiler coverage

- Type: Build
- Priority: P0
- Status: Done
- GitHub: [#12](https://github.com/wjhuang88/guiyi/issues/12) — completed by PR #27
- Goal: reject unresolved references, blocking diagnostics, and buildable documents without registered compilers before writing artifacts.
- Gate: library, CLI, and examples share strict build semantics; failed builds report every skipped document and produce no partial artifacts.
- Evidence: `docs/validation/ENG-016.md`; CI run `30561168272` (run number 112) passed on 2026-07-30.

### ENG-017 Validate artifact integrity before runtime load

- Type: Runtime
- Priority: P0
- Status: Done
- GitHub: [#13](https://github.com/wjhuang88/guiyi/issues/13) — completed by PR #28
- Goal: reject incompatible, corrupted, or semantically invalid artifacts before spawning ECS entities.
- Gate: type, version, checksum/integrity, duplicate ID, and object validation failures are atomic and structured; valid artifacts retain the repeated load/unload guarantee.
- Evidence: `docs/validation/ENG-017.md`; CI run `30562016077` (run number 118) passed on 2026-07-30.

## Done — Iteration 002

### ENG-010 Schema-driven command validation

- Type: Schema
- Priority: P1
- Status: Done
- GitHub: [#9](https://github.com/wjhuang88/guiyi/issues/9) — completed
- Implementation PR: #30
- Acceptance PRs: #31, #32, #33, #34, #35
- Governance closure PR: #38
- Goal: replace duplicated command parsing contracts with reusable schema-driven structural validation and stable field-path diagnostics.
- Gate: advertised schemas, runtime validation, constraints, schema versions, extensions, defaults, and built-in command behavior share one tested authority.
- Architecture: `docs/decisions/ADR-0015-SCHEMA-DRIVEN-COMMAND-VALIDATION.md`.
- Reference: `docs/reference/COMMAND-SCHEMA-CONTRACT.md`.
- Evidence: `docs/validation/ENG-010.md`; PR #35 CI run `30641388046` (run number 136) passed.

## Done — Iteration 003 Talos runtime baseline

### ENG-014 Talos runtime SDK integration

- Type: Integration / Architecture
- Priority: P0
- Status: Done
- GitHub: [#52](https://github.com/wjhuang88/guiyi/issues/52) — completed by PR #53
- Depends on: ENG-029 / #50 (Done).
- Goal: integrate the published `talos-runtime` SDK through a thin outer adapter and stop growing GUIYI-owned generic Agent-loop behavior.
- Dependency result: crates.io `talos-runtime = 0.10.1` is the only direct Talos dependency, with `default-features = false`, no optional Talos features, committed lockfile resolution, and an architecture gate preventing Talos dependencies from leaking into reusable GUIYI core/toolkit crates.
- Tool-adapter result: live GUIYI Tool descriptors become individual Talos `AgentTool`s through `RuntimeBuilder`, preserving Tool IDs, descriptions, and machine-readable schemas instead of using a catch-all wrapper.
- Execution result: Talos executes Queries and dry-run/applied Commands through the normal GUIYI permission, working-set, access-plan, schema, transaction, diagnostic, audit, and persistence boundaries; recoverable GUIYI Tool failures remain structured and Talos continues.
- Migration result: Talos owns first-party generic Agent/session lifecycle; `AgentLoopDriver` / `AgentHost::run` are compatibility-only with a sunset direction; Talos-facing code uses `GuiyiExecutionContext`; legacy `AgentBudget` is not duplicated as a second first-party stopping policy.
- Direct-client result: JSONL Workbench, CLI, examples, and tests remain usable without starting Talos.
- Architecture: `docs/decisions/ADR-0016-TALOS-AGENT-RUNTIME.md`.
- Evidence: `docs/validation/ENG-014.md`; PR #53 clean-head CI run 185 passed the complete suite before squash merge `5ce7dae09e55e0c40c8345d67e81bd38f44b67b4`.

## Done — Iteration 003 semantic graph baseline

### ENG-012 Project graph index

- Type: Query / Architecture
- Priority: P0
- Status: Done
- GitHub: [#54](https://github.com/wjhuang88/guiyi/issues/54) — completed by PR #55; squash merge `eed94d8d7d6a63b73c103198af1c33564ffa6bfe`.
- Depends on: ENG-014 / #52 (Done).
- Goal: maintain an incremental semantic graph rather than rebuilding it for each normal graph-backed Query, and expose reusable game-world relationships/impact to Talos and other clients.
- Source-of-truth result: `DocumentEnvelope.references` remains authoritative; `ProjectGraphIndex` is derived in-memory cache state and is not persisted as a second project truth.
- Query result: `project.references.find` and `project.impact.analyze` consume the maintained index on the normal `QueryExecutor` / `AgentHost` path while keeping their Tool IDs and schemas stable.
- Mutation result: `AgentHost` builds from complete authoritative state and refreshes only `TransactionReport.document_diffs` after successful applied Commands; dry-run, rejected, and failed Commands do not refresh graph state. Built-in create/delete coverage proves new nodes are indexed and dangling incoming references survive target deletion.
- Security result: restricted working sets neither return hidden reference sources nor traverse hidden intermediate graph nodes during impact analysis. After invalidation/rollback, `AgentHost` rebuilds from the complete authoritative store before filtering so a restricted caller cannot seed a partial shared graph.
- Recovery result: state replacement and Talos persistence rollback invalidate derived graph state; direct clients have explicit rebuild/refresh/invalidate/snapshot APIs without Talos.
- Compatibility: `QueryExecutor::execute` now takes `&mut self` because it owns derived cache lifecycle; direct `QueryHandler::execute` remains a compatibility path and `execute_indexed` has a default delegate.
- Architecture: `docs/decisions/ADR-0011-PROJECT-GRAPH.md`; `docs/reference/PROJECT-GRAPH.md`.
- Evidence: `docs/validation/ENG-012.md`; final clean-head PR #55 CI run 207 (`39888595677`) passed the complete suite before squash merge `eed94d8d7d6a63b73c103198af1c33564ffa6bfe`.

## Done — Iteration 003 semantic Stage editing baseline

### ENG-013 Stage object move/remove commands

- Type: Tactical Toolkit / Command
- Priority: P0
- Status: Done
- GitHub: [#57](https://github.com/wjhuang88/guiyi/issues/57) — completed by PR #58; squash merge `cb6c2a5016d04fd59e97926ae62b416bff6b41a0`.
- Depends on: ENG-014 / #52 and ENG-012 / #54 (Done).
- Ownership: GUIYI tactical-RPG toolkit; no Talos-specific mutation path and no engine-core dependency on toolkit code.
- Goal/result: `stage.move_object` and `stage.remove_object` are live schema-bearing semantic Commands with normal dry-run, transaction diff, structured bounds/missing-object diagnostics, permission/working-set enforcement, audit behavior, and semantic-reference/Project-Graph refresh.
- Agent-first result: a normal Stage move/remove authoring task is a discoverable typed capability rather than an Editor-only gesture; a future visual Editor invokes the same authoritative Commands.
- Compatibility: additive Tool IDs only; no Stage document or persistence-format migration.
- Reference: `docs/reference/STAGE-MODEL.md`.
- Evidence: `docs/validation/ENG-013.md`; final clean-head CI run 234 (`40724726043`) passed the complete suite on `5f7408fa55e7aad30824ed4bbae6d2e9faa230b9` before squash merge `cb6c2a5016d04fd59e97926ae62b416bff6b41a0`.

## Done — Gate 3 navigation baseline

### ENG-020 Navigation and reachability validation

- Type: Tactical Toolkit / Validation / Tools
- Priority: P0
- Status: Done
- GitHub: [#59](https://github.com/wjhuang88/guiyi/issues/59) — completed by PR #61; squash merge `80eaee3338e5a772b1b56a2b44e97f8eef73afb4`.
- Depends on: ENG-014 / #52, ENG-012 / #54, and ENG-013 / #57 (Done).
- Primary ownership: GUIYI tactical-RPG toolkit (`content`, `validation`, `tools`); no engine-core or Talos-runtime ownership change.
- Result: `StageDocument` owns defaulted blocked-cell navigation authoring data; tactical content provides deterministic Hex/Square BFS; shared validation reports blocked-cell/spawn/unreachable diagnostics; `stage.set_navigation_blocked` and `stage.reachability` are live schema-bearing capabilities.
- Agent-first result: navigation painting, traversability inspection, diagnostics, and repair are machine-facing semantic capabilities rather than Editor-only gestures. A future visual navigation client must use the same authoritative APIs.
- Security/result: normal GUIYI permission and working-set checks remain authoritative through AgentHost; direct clients remain Talos-independent and the ENG-014 adapter discovers the live Tools automatically.
- Migration: pre-ENG-020 Stage payloads remain readable through defaulted navigation data; no second navigation file or persisted graph truth.
- Compatibility: additive Tool IDs only; command capability catalog grows from 10 to 11; no Talos SDK/version/feature or external dependency change.
- Non-goals preserved: runtime movement AI, terrain costs, dynamic occupancy/collision, LOS/cover/turn rules, navmesh generation, ENG-021/022/023, visual navigation UI, generic engine-core pathfinding.
- Reference: `docs/reference/STAGE-MODEL.md`.
- Evidence: `docs/validation/ENG-020.md`; final clean-head CI run 248 (`41057321015`) passed on `70aabd59b0bfe8da138e148ab9ccbcb4600e03f7` before squash merge `80eaee3338e5a772b1b56a2b44e97f8eef73afb4`.

## Done — Gate 3 Encounter baseline

### ENG-021 Encounter document, compiler, and semantic authoring commands

- Type: Tactical Toolkit / Content / Compiler / Validation / Tools
- Priority: P0
- Status: Done
- GitHub: [#62](https://github.com/wjhuang88/guiyi/issues/62) — completed by PR #64; squash merge `1387415f7145e56632bfbca2d3562d48236bf589`.
- Depends on: ENG-014 / #52, ENG-012 / #54, ENG-013 / #57, and ENG-020 / #59 (Done).
- Primary ownership: GUIYI tactical-RPG toolkit (`content`, `validation`, `tools`), with CLI/example registration only where required by existing build/validation infrastructure.
- Result: additive `EncounterDocument` / `EncounterParticipant` authoring content, deterministic `EncounterCompiler`, structured local/project-aware validation, and semantic Stage/actor/spawn references through authoritative `DocumentEnvelope.references`.
- Agent-first result: Encounter composition is available through live `encounter.create`, `encounter.add_participant`, and `encounter.remove_participant` Commands; built-in document and Project Graph Queries remain the canonical read side, so no Editor-only table or second read model is required.
- Security/result: `encounter.add_participant` explicitly declares Encounter, Stage, and actor-definition access; supplied `stage_id` must match persisted Encounter Stage, allowing AgentHost working-set enforcement to cover every document read without creating a second Stage truth.
- Build/result: CLI and tactical demo register Stage + Encounter compilers and mark actor definitions authoring-only; strict build compiles valid Stage+Encounter content and reuses the generic unresolved-reference gate for missing documents.
- Graph/result: participant add/remove regenerates Encounter references and normal ENG-012 applied-transaction refresh updates `project.references.find` without a second graph mutation path.
- Compatibility: additive document/artifact types and Tool IDs only; command capability catalog grows from 11 to 14; no existing Stage schema/Tool migration, Talos SDK/version/feature change, external dependency, or new workspace dependency edge.
- Non-goals preserved: runtime initiative/turn scheduling/combat resolution/AI/damage/victory/rewards, conditions/effects/dialogue (ENG-022), intent-level stage playability (ENG-023), party/inventory/quest systems, visual Encounter UI, generic engine-core Encounter abstraction.
- Reference: `docs/reference/ENCOUNTER-MODEL.md`.
- Evidence: `docs/validation/ENG-021.md`; final clean-head CI run 269 (`41092509962`) passed on `5cfded23c7003e92ef7eb6741c0036e46cac220d` before squash merge `1387415f7145e56632bfbca2d3562d48236bf589`.

## Done — Gate 3 Dialogue and tactical-rule baseline

### ENG-022 Dialogue graph and condition/effect registry

- Type: Tactical Toolkit / Content / Compiler / Validation / Tools
- Priority: P0
- Status: Done
- GitHub: [#65](https://github.com/wjhuang88/guiyi/issues/65) — completed by PR #68; squash merge `742ba403e7e475784d75cb1f7c756ca065947913`.
- Depends on: ENG-014 / #52, ENG-012 / #54, ENG-013 / #57, ENG-020 / #59, and ENG-021 / #62 (Done).
- Primary ownership: GUIYI tactical-RPG toolkit (`content`, `validation`, `tools`), with CLI/example registration through existing engine infrastructure only.
- Result: additive `DialogueDocument` / node / choice content with stable IDs, deterministic `DialogueCompiler`, graph validation, and shared tactical condition/effect invocation validation using the existing GUIYI `SchemaNode` dialect.
- Rule result: deterministic condition/effect namespaces provide built-in `always` and backwards-compatible `emit_signal`; Stage Triggers and Dialogue choices use the same persisted invocation shape and the same registry-backed `TACTICAL_RULE_*` diagnostics.
- Agent-first result: `dialogue.create`, `dialogue.add_node`, and `dialogue.add_choice` are live schema-bearing Commands, while read-only `tactical.rules.catalog` is the canonical machine discovery path for rule schemas. The existing ENG-014 adapter therefore exposes them without Talos-specific code or prompt duplication.
- Security/result: normal GUIYI permission, working-set, document-access, dry-run, transaction, diff, audit, persistence, and atomic-validation boundaries remain authoritative through CommandExecutor/AgentHost.
- Build/result: CLI validation recognizes Dialogue; Stage + Encounter + Dialogue compilers participate in strict build; blocking Dialogue/rule failures produce no partial artifacts; the tactical demo authors Dialogue through semantic Commands and compiles all three tactical artifacts.
- Compatibility: Dialogue types/Tools are additive; Stage serialization and `stage.create_trigger` schema are unchanged; existing registered-valid `emit_signal` content remains valid. Previously unchecked malformed/unknown rule payloads may now fail validation intentionally.
- Capability result: command schema golden grows from 14 to 17 Commands; `tactical.rules.catalog` remains discoverable in the live combined Tool catalog.
- Dependency result: no new external dependency or Talos change; `tactical-rpg-content` adds only an internal path dependency on `guiyi-engine-schema`, with committed `Cargo.lock` synchronization.
- Non-goals preserved: runtime Dialogue VM/session/UI/localization/audio/cutscenes; runtime rule execution; world-state/quest/inventory/save semantics; generic engine-core plugin registry; visual Dialogue graph ownership; ENG-023 intent tooling.
- Reference: `docs/reference/DIALOGUE-MODEL.md` and `docs/reference/STAGE-MODEL.md`.
- Evidence: `docs/validation/ENG-022.md`; final clean-head CI run 298 (`41184421365`) passed the complete suite on exact head `f791a72961ad5b7a41465c9ed1be19fa02c6a2c9` before PR #68 squash-merged as `742ba403e7e475784d75cb1f7c756ca065947913` and Issue #65 closed.

## Done — Gate 3 intent-level tactical vertical

### ENG-023 Intent-level `tactical.make_stage_playable` Tool

- Type: Tactical Toolkit / Intent Tool / Command
- Priority: P0
- Status: Done
- GitHub: [#69](https://github.com/wjhuang88/guiyi/issues/69) — completed by PR #71; squash merge `d181a405e0578f0157621cf450ab878d33c38557`; Issue closed.
- Depends on: ENG-014 / #52, ENG-012 / #54, ENG-013 / #57, ENG-020 / #59, ENG-021 / #62, and ENG-022 / #65 (Done).
- Primary ownership: GUIYI tactical-RPG toolkit, primarily `toolkits/tactical_rpg/tools`; no Talos runtime, human-client, or generic engine-core ownership change.
- Result: live schema-bearing `tactical.make_stage_playable(stage_id, spawn_object_id?, spawn_profile?)` composes existing semantic Stage mutations into a deterministic, reviewable bounded repair intent. Machine-visible defaults are `spawn.player` / `player`; successful output includes before/after playability, ordered primitive-command plan/reason codes, and before/after diagnostics.
- Playability authority: existing `validate_stage` remains the only Stage validity authority. Intent completion means no `Error` diagnostics and no `STAGE_NO_SPAWN_POINT`; no persisted playable flag, repair truth, or second validator was introduced.
- Repair result: blocked spawn cells delegate `stage.set_navigation_blocked(..., false)`; missing-spawn repair delegates `stage.create_spawn` at the first deterministic valid unblocked `q`-major / `r`-minor grid coordinate. The complete candidate is preflighted and unsupported blockers reject atomically rather than committing partial best-effort changes.
- Delegation/transaction result: authored mutations reuse the existing primitive Command implementations inside one normal outer GUIYI Command transaction. No direct private Stage patch path, fake sub-transactions, second audit log, new Tool kind, or engine-wide composite-command subsystem was introduced.
- Security/graph result: target Stage is the declared access scope; AgentHost permission and working-set checks remain authoritative; dry-run/rejected/failed calls do not refresh Project Graph; applied success follows the existing transaction diff/audit/persistence/applied-only graph refresh path.
- Build/example result: the tactical demo creates a Stage without a spawn, repairs it through the intent Tool, then continues through existing Actor/Trigger/Encounter/Dialogue authoring, strict tactical build, and Stage runtime load. ENG-030 remains the real Talos-driven create/repair/validate/build/preview proof.
- Capability result: command schema golden grows from 17 to 18 Commands; live registry exposure automatically reaches the existing ENG-014 Talos adapter without Talos-specific code.
- Compatibility: additive Tool ID only; no Stage document/artifact schema migration, external dependency, new workspace dependency edge, or Talos SDK/version/feature change.
- Non-goals preserved: general automatic repair of all Stage diagnostics; arbitrary topology redesign; combat/AI/runtime movement; quest/world-state/inventory/party/save; visual workbench/editor automation; direct file/document patching; generic engine-core intent/planner/composite-command framework; Talos provider/planner/session/runtime changes.
- ADR assessment: no new ADR was required; no Issue #69 architecture stop condition was triggered.
- Evidence: `docs/validation/ENG-023.md`; implementation-head CI run 308 (`41648591032`) passed the complete suite on exact head `f8bcfd6c156215279e20f220810a3ab57882d5d7`. Final clean-head full CI run 311 (`41649202665`) passed on exact head `bfa5175b591b2d543e4fdf04e3f51c5e8b90ee65` before PR #71 squash-merged as `d181a405e0578f0157621cf450ab878d33c38557`.
- Rollback: remove the intent Tool/tests/golden/demo/docs while leaving primitive Stage Commands, validation, Project Graph, build/runtime, and Talos adapter intact; do not replace it with direct file mutation or Editor-private automation.

## Done — Parallel P1 quality evidence

### ENG-019 Reconcile and close residual required test coverage

- Type: Quality / CI regression evidence
- Priority: P1
- Status: Done
- GitHub: [#15](https://github.com/wjhuang88/guiyi/issues/15) — completed by PR #76 after final exact-head CI; Issue closed on merge.
- Primary ownership: GUIYI engine platform testing and CI; no Talos/provider or human-client ownership change.
- Direction contribution: a mandatory P1 contract-evidence/reliability safety net parallel to ENG-030's independently blocked **real-provider human acceptance**; does not alter Gate-4 sequence, Editor roles or GUIYI/Talos responsibilities.
- **Reconciled baseline / bounded scope:** [ENG-019 coverage inventory](../validation/ENG-019-COVERAGE-BASELINE.md) records already-tested command, graph, agent-host permission/budget/working-set, JSONL workbench, runtime lifecycle and ProjectStorage fault-recovery cases. Implementation adds only residual CLI/Preview subprocess contracts, AgentHost driver error, Query missing/nonmutation proof and category-by-category traceable test evidence. The old blanket 'mostly missing' characterization is superseded by this inventory.
- Acceptance: `AGENTS.md §13` categories mapped to named executable tests, subprocess binary success/failure/exit/JSON/stdout/stderr, structured error and non-partial artifacts, host driver-failure termination, read-only missing Query, and count-by-category final validation with all original examples and full CI passing.
- Dependencies: earlier ENG-006..017 and ENG-020..023 regression suites (Done). Independently scoped from ENG-030/PR #74; do not touch its feature branch or turn mock CI into real-provider acceptance.
- Non-goals: production semantics/API changes, new Tool IDs, provider/session/planner, new SDK dependencies, UI, generalized test framework, migration work, ENG-027 reproducibility improvements.
- Compatibility: test-only additions, no content/API/schema migration, no dependency direction change; a discovered product bug requires a separate authorized owning Story.
- ADRs/reads: `AGENTS.md`, `docs/sop/QUALITY-GATES.md`, `docs/sop/DIRECTION-GOVERNANCE.md`, ADR-0007/0008/0010/0012/0013/0016, and relevant protocol/session/storage/artifact references.
- Validation/rollback: full clean-head Rust, four repository Python gates, three mainline examples; per-category exact executable-test counts. Rollback only the newly added tests/inventory, never prior safety regressions.

ENG-019 first passed docs-only Ready promotion PR #75 / CI run 358, then completed test-only implementation PR #76 with `docs/validation/ENG-019.md` category counts and full CI. This is a parallel P1 reliability improvement, **not** ENG-030 real-provider proof. ENG-030 still requires separate operator acceptance; ENG-024/025 and ENG-027 remain Proposed.

## Done — Parallel P1 reproducibility and supply-chain maintenance

### ENG-027 Pin builds, correct licensing and retire the stale package manifest

- Type: GUIYI platform maintenance / CI supply-chain reproducibility
- Priority: P1
- Status: Done
- GitHub: [#17](https://github.com/wjhuang88/guiyi/issues/17) — Closed, PR #79 squash-merged as `b26305ab7dd968e25213c20a493df0c4f7caac34`
- Evidence: [ENG-027 validation record](../validation/ENG-027.md), docs-only Ready PR #78 / full CI 373, implementation PR #79 / pinned CI 375 and final exact-head full CI 378 (`786017224fd603b4640ff5e722a874a81350c7a9`)
- Primary owner: GUIYI engine platform build/release and repository CI; protects the Agent-first workflow without affecting Talos/provider, toolkit or a second Editor truth.
- Direction: parallel mandatory P1 reliability/compatibility gap while ENG-030's actual real-model acceptance is HUMAN REQUIRED / BLOCKED. Does not change the primary Gate-4→5 sequence.
- **Reconciled baseline and Ready acceptance:** [ENG-027 contract](../validation/ENG-027-READY-CONTRACT.md). `Cargo.lock` is **already tracked**; Cargo/Actions Dependabot **already configured**. Required work fixes placeholder repository URL, pins Rust `1.99.1` and the CI Actions to reviewed immutable commit SHAs, uses Cargo `--locked`, installs complete Apache-2.0 alongside existing MIT text, retires stale `PACKAGE-MANIFEST.json`, documents fresh-release manifests, and adds a fail-closed stdlib-only reproducibility gate.
- Acceptance: upstream tag→commit SHAs verified and pin comments documented; exact-head full CI/three mainline executable examples green; repository verifier negative tests for floating action/toolchain/truncated license; `cargo metadata --locked` succeeds; docs/release notes truthful.
- Dependencies: ENG-019 Done, completed Talos integration and existing pinned Cargo dependency/lock; no dependency/features/version upgrades beyond toolchain pin.
- Non-goals: new `cargo-deny` security advisory gate, release publishing, new tool or schema IDs, engine behavior, migration, provider changes, reinvention of package/project truth.
- Compatibility/rollback: no serialized migrations; only meta/build scripts and license/docs. Rollback via reviewed immutable action/toolchain changes, never silently reintroducing floating dependency versions. If license or packaging policy requires new product behavior, stop and open an owning Story.
- Governance was followed: docs-only Ready promotion PR #78 passed complete CI 373 and squash-merged to main before feature PR #79 started. Implementation and tests in PR #79 passed exact-head CI 378 and were squash-merged; no human operator acceptance was required for this maintenance Story.

## Done — Parallel P1 Talos SDK compatibility maintenance

### ENG-032 Track published Talos Runtime SDK releases

- Type: GUIYI engine platform maintenance / outer Talos SDK compatibility
- Priority: P1
- Status: Done
- GitHub: [#85](https://github.com/wjhuang88/guiyi/issues/85) — Closed; [PR #87](https://github.com/wjhuang88/guiyi/pull/87) merged as `9a1a62c08f0c7a74935564352386202874862aed`.
- Evidence: [ENG-032 validation](../validation/ENG-032.md). Code-head CI 392, isolated locked-only four-example CI 395 and [final exact-head CI 398](https://github.com/wjhuang88/guiyi/actions/runs/46667055474) passed before merge.
- Authorization: implementation begins only after the docs-only Ready promotion PR passes full exact-head CI and merges.
- Scope: [ENG-032 Ready contract](../validation/ENG-032-READY-CONTRACT.md). Upgrade the exact pin from crates.io `talos-runtime = "=0.10.1"` to published non-yanked `=0.11.2`; keep `default-features = false` and only the outer adapter's direct SDK dependency. Actual Cargo registry-generated lockfile; minimal SDK API migration only.
- Ownership and direction: GUIYI engine platform / outer Talos adapter compatibility under ADR-0016; user-requested maintenance, not a new product sequence. No provider/planner/session ownership shift.
- Acceptance: verify published registry release, Rust compatibility and dependency closure; adapter integration/security/transaction/persistence/structured rejection regressions, full exact-head pinned/locked workspace CI; isolated ENG-030 integration and retest against updated baseline without claiming genuine model acceptance. Keep ENG-031 Bevy upgrade separate; serialize merges and repeat CI on final combined baseline. No merge until compatibility evidence is complete.
- Non-goals: Git/path dependencies, additional direct Talos implementation crates, optional SDK features, provider selection, Rust or Bevy upgrades, new content or Tool semantics, auto-merge of pre-1.0 breaking releases.
- Compatibility/rollback: revert SDK requirement, Cargo-generated lockfile and any necessary adapter adjustments together. Update current SDK-version documentation only after verified upgrade; historical evidence remains unchanged. Future reviewed weekly crates.io release follow-up through existing Cargo Dependabot.

## Done — Parallel P1 Bevy compatibility maintenance

### ENG-031 Coordinate stable Bevy upgrade and follow upstream versions

- Type: GUIYI engine platform maintenance / Bevy compatibility
- Priority: P1
- Status: Done
- GitHub: [#83](https://github.com/wjhuang88/guiyi/issues/83) — Closed; [PR #89](https://github.com/wjhuang88/guiyi/pull/89) merged as `b537d1466e4b9c8641a72ce9724e04dc67913c56`.
- Evidence: [ENG-031 validation](../validation/ENG-031.md). Clean locked CI 402, isolated combined four-example CI 403 and [final exact-head CI 406](https://github.com/wjhuang88/guiyi/actions/runs/51912678327) passed before merge.
- Authorization: implementation begins only after the docs-only Ready promotion PR passes full exact-head CI and merges.
- Scope: [ENG-031 Ready contract](../validation/ENG-031-READY-CONTRACT.md). Upgrade `bevy_app` and `bevy_ecs` from locked 0.19.1 to stable 0.20.1 together, use Cargo-generated lockfile, preserve feature flags and headless semantics, group future Bevy-family Dependabot updates.
- Ownership and direction: GUIYI engine platform runtime compatibility; user-requested parallel maintenance, not a new primary product sequence.
- Acceptance: upstream migration guide; no mixed 0.19/0.20 Bevy families or unrelated dependency upgrades; complete pinned/locked CI, runtime lifecycle/artifact-integrity and Preview regression proof; explicit integration and retest of ENG-030 against updated baseline without claiming real-model acceptance. Separate upgrade branch and no merge until compatibility evidence is complete.
- Non-goals: Rust or Talos SDK upgrades, visual renderer, new product features or domain/protocol/schema changes; no auto-merge of breaking pre-1.0 minor updates.
- Compatibility/rollback: review minimal API changes; revert dependency requirements, generated lockfile and related adjustments together. No content/save migration authorized.

## Ready — Parallel P2 architecture evidence

### ENG-028 Expand ten priority ADRs into implementation-grade guidance

- Type: Architecture documentation / safety and compatibility traceability
- Priority: P2
- Status: Ready
- GitHub: [#18](https://github.com/wjhuang88/guiyi/issues/18) — Open; **manual architecture review required before Done**
- Authorization: the docs-only Ready promotion PR must pass full CI and merge before implementation starts.
- Primary owner: GUIYI engine platform architecture documentation; respect Talos outer-runtime responsibility and do not expand a second Agent framework.
- Baseline and acceptance: [ENG-028 READY contract](../validation/ENG-028-READY-CONTRACT.md). Clarify ten priority ADRs (0002/0003/0007/0008/0009/0010/0011/0012/0013/0014) without changing status or prior decisions. For each: context/alternatives/costs, current invariants vs gaps, failure/recovery, compatibility/migration, performance assumptions, exact tests/Stories and supersession conditions.
- Critical non-goals: no new code/features/CI, no undocumented nested or concurrent transaction guarantee, no claim that ENG-018 undo/redo is shipped, no Editor-only authoring source, no Talos model/provider/session implementation and no equivalent of ENG-030 real-provider acceptance.
- **HUMAN REQUIRED / NOT RUN:** a separate human architecture review of consistency and independent implementability must record reviewer/date/exact head/PASS or FAIL before Done; docs link and CI green are necessary but insufficient.
- Validation: exact-head full workspace and Python repository gates; complete [ENG-028 report](../validation/ENG-028-READY-CONTRACT.md) and operator review record; no serialized migration. Rollback is a reviewed documentation-only revert that preserves original accepted ADR history.

## Ready — Gate 4 real Talos-driven production proof

### ENG-030 Real Talos-driven tactical playable-slice demo

- Type: Integration / Agent-first executable proof / Project workflow
- Priority: P0
- Status: Ready
- GitHub: [#72](https://github.com/wjhuang88/guiyi/issues/72) — Open; Issue acceptance criteria are the implementation contract.
- Dependencies: ENG-014 / #52, ENG-012 / #54, ENG-013 / #57, ENG-020 / #59, ENG-021 / #62, ENG-022 / #65, and ENG-023 / #69 (Done).
- Primary owner: GUIYI engine platform's **outer Talos integration and executable demo**. Talos exclusively owns model/provider, planning, conversation/turn/session, retry and stopping; the tactical toolkit remains the owner of game semantics; GUIYI retains domain execution, security, documents, validation, build, preview, and persistence.
- North-star contribution: a real Talos Runtime session with an operator-provided real model discovers live GUIYI Tools, inspects documents, consumes authentic structured Stage diagnostics, chooses a semantic dry-run/apply repair, validates, strictly builds Stage+Encounter+Dialogue, headlessly previews the built Stage artifact, and leaves a reviewable transaction/audit packet. A scripted Tool tape or mock driver does not constitute product proof.
- Baseline: `GuiyiTalosAdapter` already registers live schema-bearing Commands/Queries with the published `talos-runtime` SDK (original ENG-030 baseline 0.10.1; ENG-032 verifies 0.11.2 in isolation; `default-features = false`); ENG-023 added bounded intent repair. Existing `guiyi-engine-cli validate/compile` and `guiyi-engine-preview` are headless executables, but project validation/build/preview are not currently separately Talos-callable through the live AgentHost Tool catalog.
- Capability-gap scope: minimal **demo-scoped, schema-bearing operational Talos Tools** may bridge project validation, strict build, and preview to existing GUIYI validator/`BuildPipeline`/`StageRuntimeManager` APIs. They must share the authoritative project/persistence view, explicitly enforce `RunValidation`/`RunBuild`/`RunPreview` and project working-set permissions, and return structured errors. They are an interim *documented* gap rather than a second permanent catalog, authoring truth, persistence path, or generic Tool kind; stable platform-wide Tools require separate change-control.
- Provider contract: accept an operator-injected real `Arc<dyn talos_runtime::LanguageModel>` using the published RuntimeBuilder surface. No GUIYI model client, provider selection/credential store, prompt planner/retry framework, direct `talos-provider` dependency, or second Agent loop. The actual model chooses Tools in response to schemas and structured results.
- Acceptance: real Talos events and result-aware tool decisions (not a hard-coded tape); Stage/Encounter/Dialogue authored by existing typed Commands; `STAGE_NO_SPAWN_POINT` or another real diagnostic observed **before** a dry-run/apply `tactical.make_stage_playable` repair; explicit Talos-requested validation, three-artifact strict build, preview of that build's Stage artifact; security/working-set/rejection continuation; restart-safe documents/references; redacted transaction/audit and derived review packet. See Issue #72 for complete scenarios.
- CI and proof: deterministic data-dependent provider fixture tests cover branching, atomic failure, permission/working-set, strict no-partial build, runtime lifecycle, persistence and direct-client regressions. A sanitized execution using an **actual model provider** is separately mandatory to mark ENG-030 Done. If real provider credentials are unavailable, record the gap and do not claim the Story finished on CI fixture evidence alone.
- Dependencies and compatibility: no Talos SDK version/feature/Git change; no new provider stack; no Stage/Encounter/Dialogue/rule schema migration; existing Tool IDs unchanged; no reversed engine/toolkit dependency edges or alternative Project Graph/persistence/artifact truth.
- Non-goals: generic GUIYI Agent runtime/planner/provider; Editor/GUI automation (ENG-024); game-specific combat/quest/world-state/party/inventory/save; arbitrary tactical repair; raw file or shell-based authoring shortcuts.
- ADR / stop conditions: no new ADR expected for the scoped proof. Stop and run separate change-control for a new stable engine Tool kind/public platform API, new Talos dependencies/features, changed generic transaction/audit authority, or any second project truth.
- Rollback: remove only ENG-030 demo/fixture/operational adapters/tests/docs/evidence; leave ENG-014..023 semantic capabilities and GUIYI/Talos authority intact. Implementation starts from the new authorized main after this docs-only promotion PR passes full CI and merges; final implementation merge requires full clean-head CI and real-provider product evidence.

## Ready — Parallel P1 transaction safety

### ENG-018 Make undo and redo audited, permission-aware transaction operations

- Type: Command / durable domain execution safety
- Priority: P1
- Status: Ready
- GitHub: [#14](https://github.com/wjhuang88/guiyi/issues/14) — Open
- Dependencies: ENG-008 and ENG-011 (Done).
- Authorization: implementation starts only after this docs-only Ready promotion passes full exact-head CI and merges.
- Primary owner: GUIYI engine platform / transaction and ProjectStorage authority. No Talos generic lifecycle or Editor-only mutation path.
- Scope: [ENG-018 Ready contract](../validation/ENG-018-READY-CONTRACT.md). Versioned committed-journal replay, strict project-wide LIFO undo/redo; no selective/cascading undo; new authoritative mutation invalidates redo; unsupported historical entries are barriers. Explicit target and expected head, verified document snapshots/hashes/manifest mapping, permission/working-set/dry-run, new durable reversal audit and graph refresh. Fix restart transaction ID uniqueness and Workbench preview persistence in the shared boundary.
- Acceptance: both persisted clients discover and execute the same authorized reversal Tools; permission/working-set/redaction, exact preview without writes, create/modify/delete/redo and restart, dependency/conflict/legacy barriers, stale/corrupt snapshot and failure-injection atomicity, full pinned locked CI and applicable ENG-030 fixture compatibility. Preserve operator proof requirement.
- Non-goals: arbitrary historical edits, asset/build/autosave rollback, multiwriter, UI or save/schema migration. Remove public unaudited snapshot replacement; rollback retains durable audit and fails closed for unsupported metadata.

## Proposed — Synced GitHub issue intake

### ENG-026 Enforce GitHub branch protection and Story/PR governance

- Type: Governance
- Priority: P1
- Status: Proposed
- GitHub: [#16](https://github.com/wjhuang88/guiyi/issues/16) — Open
- Goal: enforce pull requests, required checks, branch protection, Story linkage, repository labels, and auditable exceptions in GitHub.
- Promotion gate: document a solo-maintainer review and emergency policy that cannot silently bypass required checks.



## Proposed — Product direction

- ENG-024 Human transaction-review and spatial-inspection workbench.
- ENG-025 Content and save schema migration framework.
