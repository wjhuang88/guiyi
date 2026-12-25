# GUIYI Engine

[English](README.md) · 简体中文

GUIYI 是一套基于 Bevy 的游戏内容开发工具。你可以在命令行中为战棋 RPG 创建六边形网格关卡、设置出生点、编排遭遇战和对话，构建前检查文档引用，再把编译好的关卡加载到 Bevy ECS 中。

**当前为 Alpha 版**。以下示例从源码运行，无需 AI 账号或图形界面。预览会输出关卡加载报告，不会显示地图或进入可操作的战斗。

## 跑通第一个关卡

通过 [rustup](https://rustup.rs/) 安装 Rust，在仓库根目录打开终端。[工具链配置](rust-toolchain.toml)指定了 Rust 1.99.1。首次构建需要联网下载工具链和 `Cargo.lock` 锁定的依赖。

### 1. 创建项目

用一个尚不存在的目录或空目录作为 `my-game`。后续命令都在仓库根目录执行。

```bash
cargo run --locked -p guiyi-engine-cli -- init --path my-game --name "My Game"
cargo run --locked -p guiyi-engine-cli -- doctor --project my-game --json
```

如果 `doctor` 报告中出现 `"ok": true`，说明项目结构检查通过。项目清单 `my-game/engine-project.json` 列出了需要加载的文档。打开项目下的 `content/stages/demo.stage.json`，可以看到一张 8 × 8 的六边形网格地图，玩家出生点位于 `(1, 1)`。

### 2. 校验并编译内容

```bash
cargo run --locked -p guiyi-engine-cli -- validate --project my-game --json
cargo run --locked -p guiyi-engine-cli -- compile --project my-game --out artifacts --json
```

`validate` 会检查内容和文档之间的引用。确认 `ok` 为 `true` 后再编译。`--out artifacts` 相对于项目目录解析，编译结果会写入 `my-game/artifacts/`。源文档保存在 `content/` 下，每次修改内容后都要重新编译。

### 3. 预览关卡

```bash
cargo run --locked -p guiyi-engine-preview -- --artifact my-game/artifacts/stage.demo.artifact.json --json
```

看到 **`"status": "ready"`** 就说明关卡加载成功。`stage_instance` 标识本次加载的关卡实例，`entity_count` 表示当前世界中的实体数量。预览程序打印报告后会自动退出。

示例项目首次加载时会输出以下报告。

```json
{
  "artifact": "artifact.stage.demo",
  "entity_count": 4,
  "stage_instance": "stage-instance-00000001",
  "status": "ready"
}
```

## 用脚本或 AI 操作项目

脚本和 AI 客户端可以调用同一套命令和查询。先查看可用工具及其输入格式，再用 Workbench 以只读方式列出项目文档。下面的管道命令适用于 Bash 和 Zsh。

```bash
cargo run --locked -p guiyi-engine-cli -- capabilities --json
printf '%s\n' '{"id":"1","tool":"project.documents.list","input":{},"dry_run":false}' |
  cargo run --locked -p guiyi-engine-editor --bin guiyi-engine-workbench -- --project my-game --read-only
```

Workbench 从标准输入逐行读取 JSON 请求，每次调用向标准输出写入一行 JSON 结果。请逐条检查 `status`。即使某次调用被拒绝，进程仍可继续处理后续请求。

**在新项目中试着写入一个关卡。** [示例文件](protocol_examples/create_stage.jsonl)包含四次调用，依次模拟创建 `stage.ai`、正式保存关卡、添加玩家出生点、校验关卡。完整示例在每个新项目中运行一次即可。如果只想查看拟议变更，只把文件第一行传给 Workbench。

```bash
cargo run --locked -p guiyi-engine-editor --bin guiyi-engine-workbench -- --project my-game < protocol_examples/create_stage.jsonl
```

重复第 2、3 步，将预览文件名换成 `stage.ai.artifact.json`，就能检查新关卡是否加载成功。要接入 AI，可通过 [Talos 适配器](integrations/talos_runtime)将工具目录接入 Talos，由 Talos 管理模型调用和对话。授予写权限前，建议先了解[会话权限与操作次数限制](docs/reference/AGENT-SESSIONS.md)。

## 常见问题

| 现象 | 处理方法 |
| --- | --- |
| `init` 提示目录非空 | 新项目请换用空目录。已有项目直接运行 `doctor`，将 `--project` 指向包含 `engine-project.json` 的目录。 |
| 编译器拒绝构建 | 使用相同的 `--project` 参数运行 `validate --json`，根据诊断代码和文档 ID 定位问题，修复后重新校验。 |
| 预览失败或内容没有更新 | 确认上次编译成功，且 `--artifact` 指向本次生成的关卡 `.artifact.json` 文件。加载失败时查看 `error.code` 和 `error.details`。 |

## 延伸阅读

- **游戏内容** · [示例项目](sample_projects/agent_tactical_demo) · [关卡](docs/reference/STAGE-MODEL.md) · [遭遇战](docs/reference/ENCOUNTER-MODEL.md) · [对话](docs/reference/DIALOGUE-MODEL.md)
- **开发集成** · [命令与查询协议](docs/reference/COMMAND-QUERY-PROTOCOL.md) · [运行时产物](docs/reference/RUNTIME-ARTIFACT-CONTRACT.md) · [Rust 示例](examples)
- **项目资料** · [文档索引](docs/README.md) · [更新日志](CHANGELOG.md) · [贡献指南](CONTRIBUTING.md) · [安全问题反馈](SECURITY.md)

可任选 [MIT](LICENSE-MIT) 或 [Apache 2.0](LICENSE-APACHE) 许可协议。
