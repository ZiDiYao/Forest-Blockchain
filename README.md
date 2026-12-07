# Forest

A desktop, code-authored shared world. Creators write programs that generate
buildings, trees, bridges, and other static creations. Programs may observe
published geometry and generate their own creations around it. Authors retain
control of their own code and objects.

## Foundation status

This repository establishes the project structure and dependency boundaries.
It is not yet a playable world or a secure player-code runtime.

Available now:

- A Rust workspace with three applications and seven library crates.
- An opt-in native Bevy window with a minimal graphics smoke scene.
- An executor startup check evaluating a fixed, trusted QuickJS expression.
- A localhost world-node health endpoint.
- A private TypeScript SDK package containing provisional data contracts.
- English architecture documents and CI checks.

Not implemented: code editor, player-program execution API, TypeScript runtime
compilation, executor IPC, mesh-result adapter, cartoon shader, publishing,
ownership enforcement, dependency scheduling, persistence, authentication,
world synchronization, federation, or blockchain consensus. Example directories
are scenario specifications, not runnable player programs.

## Requirements

- Rust **1.100.1**, pinned in `rust-toolchain.toml`; Cargo installs the requested
  toolchain components through rustup.
- A C/C++ build toolchain for QuickJS. On macOS, install Xcode Command Line Tools.
- Node.js **24.x** and npm **11.x** for the SDK workspace.
- Native graphics mode additionally requires a supported GPU/driver and a desktop
  session. On Ubuntu, install `build-essential pkg-config libx11-dev libxi-dev
  libxrandr-dev libxcursor-dev libxinerama-dev libxkbcommon-dev libwayland-dev
  libudev-dev libvulkan-dev`. Windows requires the MSVC C++ build tools and SDK.

## Getting started

From the repository root:

```sh
npm ci
npm run typecheck
npm run build
cargo check --workspace --locked
cargo test --workspace --locked
```

The default desktop command prints bootstrap guidance without opening a window:

```sh
cargo run -p forest-desktop --locked
```

Launch the native graphics smoke scene explicitly:

```sh
cargo run -p forest-desktop --features native --locked
```

The first native build downloads and compiles the graphics stack. The scene is
a fixed cube, light, and camera; it does not yet display player-generated output.

Check the embedded script engine:

```sh
cargo run -p forest-executor --locked
```

Start the local node, then check health from another terminal:

```sh
cargo run -p forest-world-node --locked
```

```sh
curl --fail http://127.0.0.1:4200/health
```

The endpoint returns `{"status":"ok","stage":"foundation","protocol_version":1}`. The node binds
only to loopback and has no publish or arbitrary-script execution endpoint.

## Repository map

| Location | Responsibility |
| --- | --- |
| `apps/desktop` | Desktop entry point; future editor, preview, and node connection |
| `apps/executor` | Separate process entry point for the future restricted script host |
| `apps/world-node` | Independently runnable node; health endpoint only today |
| `crates/model` | Engine-independent identifiers and shared data contracts |
| `crates/geometry` | Geometry and spatial-query boundary; validated bounds today |
| `crates/runtime` | Script-host boundary and trusted engine smoke check |
| `crates/world` | World rules and dependency metadata |
| `crates/render` | Bevy-specific presentation, behind the `native` feature |
| `crates/protocol` | Provisional node protocol metadata |
| `crates/storage` | Storage boundary and artifact metadata; no database driver yet |
| `packages/sdk` | Provisional TypeScript authoring contracts |
| `examples` | Planned house, tree, and shared-neighborhood scenarios |
| `assets` | Official visual-asset policy and future example packs |
| `tests` | Cross-component verification plan |
| `docs` | Architecture, formats, SDK, world rules, and decisions |

Bevy stays inside the presentation layer. The player SDK and core world model
must not expose Bevy entities or grant access to other authors' mutable objects.

## Design documents

- [Architecture](docs/architecture.md)
- [Creation format](docs/creation-format.md)
- [SDK design](docs/sdk-design.md)
- [World rules](docs/world-rules.md)
- [Foundation decision](docs/decisions/0001-project-foundation.md)

## Development checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p forest-desktop --features native --locked
npm ci
npm run typecheck
npm run build
```

Both lockfiles are committed. Headless checks do not enable GPU/window features;
CI separately compiles the native desktop path on Linux, macOS, and Windows.
It does not open a window or assert visual correctness.

## First delivery sequence

1. Adapt a generated creation result into native meshes and shared materials.
2. Run an authored program through a restricted SDK in the executor.
3. Replace a local preview after code changes; preserve the last valid result.
4. Query a house snapshot to generate a surrounding tree.
5. Publish and subscribe between two clients and a node.
6. Implement author-approved dependency regeneration.

Independent community nodes are an architectural goal. Membership, regional
authority, conflict resolution, and any on-chain role require separate decisions;
the repository name does not imply those mechanisms already exist.
