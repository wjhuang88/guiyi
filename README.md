# GUIYI Engine

English · [简体中文](README.zh-CN.md)

GUIYI is a Bevy-based toolkit for building and checking game content from the command line. Its tactical RPG tools let you define hex-grid stages, spawn points, encounters and dialogue. You can catch broken references before a build and load a compiled stage into Bevy ECS without launching a game window.

**Alpha** · The quickstart runs locally from source. You need neither an AI account nor a graphics display. Preview reports what loaded into the world. It does not render a map or start a playable battle.

## Load your first stage

Install [Rust via rustup](https://rustup.rs/) and open a terminal at the root of this repository. The [toolchain file](rust-toolchain.toml) selects Rust 1.99.1. Allow network access for the first build to download the toolchain and the dependencies pinned in `Cargo.lock`.

### 1. Create a project

Choose a new or empty directory for `my-game`. Keep running commands from the repository root.

```bash
cargo run --locked -p guiyi-engine-cli -- init --path my-game --name "My Game"
cargo run --locked -p guiyi-engine-cli -- doctor --project my-game --json
```

Look for `"ok": true` in the doctor report. The project manifest, `my-game/engine-project.json`, lists the documents to load. The first one, `content/stages/demo.stage.json`, defines an 8 × 8 hex grid with a player spawn at `(1, 1)`.

### 2. Validate and compile

```bash
cargo run --locked -p guiyi-engine-cli -- validate --project my-game --json
cargo run --locked -p guiyi-engine-cli -- compile --project my-game --out artifacts --json
```

Validation checks the content and its references. Continue when `ok` is true. The output path is relative to the project, so the compiled stage lands in `my-game/artifacts/`. Keep your source documents in `content/`. Recompile after edits to refresh the artifacts.

### 3. Preview the compiled stage

```bash
cargo run --locked -p guiyi-engine-preview -- --artifact my-game/artifacts/stage.demo.artifact.json --json
```

Look for **`"status": "ready"`**. The `stage_instance` field identifies the loaded stage and `entity_count` tells you how many entities are in the world. The preview exits after printing the report.

The starter project produces this report on its first load.

```json
{
  "artifact": "artifact.stage.demo",
  "entity_count": 4,
  "stage_instance": "stage-instance-00000001",
  "status": "ready"
}
```

## Automate content changes

Scripts and AI clients can use the same commands and queries. List the available tools and their input schemas, then ask the Workbench to list the documents in your project. The pipe examples use Bash or Zsh.

```bash
cargo run --locked -p guiyi-engine-cli -- capabilities --json
printf '%s\n' '{"id":"1","tool":"project.documents.list","input":{},"dry_run":false}' |
  cargo run --locked -p guiyi-engine-editor --bin guiyi-engine-workbench -- --project my-game --read-only
```

Workbench reads one JSON call per line and writes one JSON result per call. Check each result's `status`. A rejected call can be followed by a successful one in the same process.

**Try a write on the new project.** The [four calls in this example](protocol_examples/create_stage.jsonl) first simulate creating `stage.ai`, then save it, add a player spawn and validate the stage. Run this once per fresh project. To inspect only the proposed change, pipe just the first line into Workbench.

```bash
cargo run --locked -p guiyi-engine-editor --bin guiyi-engine-workbench -- --project my-game < protocol_examples/create_stage.jsonl
```

Repeat steps 2 and 3 with `stage.ai.artifact.json` as the preview file. For an AI integration, the [Talos adapter](integrations/talos_runtime) connects the tool catalog to Talos, which manages the model and conversation. See [session permissions and action limits](docs/reference/AGENT-SESSIONS.md) before granting write access.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| `init` reports a nonempty directory | Use a fresh path. For an existing project, start with `doctor` and point `--project` at the folder containing `engine-project.json`. |
| Compilation refuses the project | Run `validate --json` with the same `--project`. Use the diagnostic codes and document IDs to locate errors, then validate again. |
| Preview fails or shows old content | Check the last compile succeeded and pass its Stage `.artifact.json` file to `--artifact`. For a load failure, inspect `error.code` and `error.details`. |

## Explore further

- **Game content** · [Sample project](sample_projects/agent_tactical_demo) · [Stages](docs/reference/STAGE-MODEL.md) · [Encounters](docs/reference/ENCOUNTER-MODEL.md) · [Dialogue](docs/reference/DIALOGUE-MODEL.md)
- **Integration** · [Command and query protocol](docs/reference/COMMAND-QUERY-PROTOCOL.md) · [Runtime artifacts](docs/reference/RUNTIME-ARTIFACT-CONTRACT.md) · [Rust examples](examples)
- **Project** · [Documentation](docs/README.md) · [Changes](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

Licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
