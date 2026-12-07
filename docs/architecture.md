# Architecture

Forest Blockchain is a desktop application for creating a shared, stylized world through code. Players write programs that generate buildings, plants, bridges, and other objects. A creation can inspect public world geometry and generate its own geometry in response, without changing another player's source or output.

This document describes the intended architecture. The foundation establishes package boundaries and development infrastructure; it does not yet implement the complete execution, publishing, or synchronization pipeline.

## Foundation status

The initial desktop application has a headless bootstrap path and an optional native Bevy smoke scene. The native feature is checked separately from the fast default workspace checks. It is not yet an authoring editor. The executor performs a fixed QuickJS startup check; it does not accept arbitrary player programs or implement IPC and world bindings. The node exposes a local health endpoint only, without publication or world synchronization.

The SDK package provides provisional TypeScript types, not an executable geometry/runtime library. Example directories contain scenario specifications rather than runnable creations. Storage contains metadata boundaries, not a working database adapter. Protocol metadata is provisional and is not a stable wire-compatibility promise. Consult the root README for executable commands and current verification steps.

## Product constraints

- Code is the only authoring mechanism. Viewing, selecting, navigating, and debugging do not grant direct geometry-editing capabilities.
- The first release generates static creations. There is no per-frame player update function, aging system, or historical simulation.
- A generation consumes a versioned world snapshot and produces owned scene data.
- Local drafts can be previewed without publishing changes to other players.
- The renderer controls the common cartoon visual language. Players control geometry, colors, textures, and supported material parameters.
- Geometry-based interactions do not require both authors to implement a named interaction protocol. Semantic actions require an explicit, compatible interface and permission.

## Repository boundaries

The table describes each package's intended responsibility. Its current implementation remains limited to the foundation status above.

| Location | Responsibility |
| --- | --- |
| `apps/desktop` | Native desktop application, local workspace, editor integration, preview jobs, and node connection. |
| `apps/executor` | Process entry point for isolated generation jobs. |
| `apps/world-node` | Independently deployable world service and application wiring. |
| `crates/model` | Engine-independent creation, geometry, resource, ownership, and version data. |
| `crates/geometry` | Geometry construction and read-only spatial query algorithms. |
| `crates/runtime` | Script engine integration, SDK bindings, execution budgets, and job results. |
| `crates/world` | World state, snapshots, authorization, placement validation, dependencies, and publication. |
| `crates/render` | Conversion of creation data to Bevy assets/entities and shared visual settings. |
| `crates/protocol` | Versioned messages between clients, executors, and nodes. |
| `crates/storage` | Persistence of source packages, generated artifacts, resources, and snapshots. |
| `packages/sdk` | TypeScript API available to player programs. |
| `examples` | Editable player projects and interaction scenarios. |

An application composes libraries; shared libraries do not depend on application entry points. `model` must not depend on Bevy, QuickJS, a database, or a network service. Bevy integration belongs in `render` and desktop application wiring. Core world rules must be usable by a headless node.

```mermaid
flowchart TD
    Editor[Desktop code workspace] --> Job[Local generation job]
    Job --> LocalExecutor[Local executor process]
    LocalSnapshot[Versioned preview snapshot] --> LocalExecutor
    LocalExecutor --> LocalOutput[Draft creation output]
    LocalOutput --> Preview[Local preview validation]
    Preview --> Renderer[Bevy renderer]
    Editor --> Publish[Publish source revision]
    Publish --> Node[World node]
    Node --> NodeExecutor[Node executor process]
    NodeSnapshot[Pinned node world snapshot] --> NodeExecutor
    NodeExecutor --> NodeOutput[Node-generated creation output]
    NodeOutput --> Commit[Node validation and version commit]
    Commit --> Store[Artifact and snapshot storage]
    Commit --> Clients[Region subscribers]
    Clients --> Renderer
```

Both executor paths use the same runtime and geometry contract. Draft results are not trusted world commits: the node controls the accepted input revisions, validates authorization, and applies its execution policy before publication.

## Technology decisions

- Rust workspace for native applications and shared libraries.
- Bevy for desktop scene rendering. Custom generated meshes are the interchange boundary; players do not receive Bevy entities or engine APIs.
- TypeScript as the authoring language, compiled to JavaScript before execution. Type checking is a development aid, not a security boundary.
- QuickJS through `rquickjs` for restricted script execution. The executor runs separately from the desktop and node processes.
- A native editor panel is planned. Its final integration is a separate implementation decision; Monaco/WebView embedding and egui editing are not part of this foundation. An external-editor workflow can reuse the same future generation-job API.
- SQLite and local files are suitable initial persistence targets once persistence is implemented. No database driver is required by the foundation. A hosted node can later use PostgreSQL and object storage behind the same domain boundaries.
- Tokio and Axum are the intended node networking stack. Foundation dependencies or entry points do not imply a functioning public server.

Dependency versions and supported platforms are maintained in manifests and lockfiles, not duplicated here.

## Generation pipeline

1. The desktop compiles a draft and creates a job with a generation ID, pinned SDK/runtime versions, parameters, seed, and world snapshot reference.
2. The executor receives only that job's approved resources and public snapshot data.
3. SDK operations construct engine-independent scene data. Reads record object/property dependencies and spatial query regions.
4. Validation checks data shape, finite numeric values, geometry limits, resource references, ownership, and placement rules.
5. The desktop replaces only the relevant preview subtree. Failed jobs preserve the previous successful preview; stale job results are discarded by generation ID.
6. Publishing submits an authored revision. A node verifies authorization, generates or verifies the artifact under its execution policy, and commits a world revision.
7. Nearby clients receive the committed change and fetch the generated artifact. Clients need not execute every visible player's code.

Network and executor payloads should carry binary geometry buffers or artifact references rather than large JSON vertex arrays. Content-addressed immutable assets allow cache reuse. Early scaffolding may use simpler representations, but it must preserve the separation between source, output, and world instance.

## Dependencies and updates

Reading an object records its identity, revision, and relevant data category. A spatial query also records its region and filter so that newly added objects can invalidate the result. Merely recording current query hits is insufficient.

A world instance chooses pinned dependencies (the provisional Rust `Fixed` policy) or author-authorized follow updates. A follow update regenerates output without editing the author's source. Each resulting artifact records the exact dependency versions it used. The first implementation rejects cyclic dependencies and reports the dependency chain rather than attempting indefinite convergence. Current foundation types describe these policies; scheduling and cycle enforcement are not implemented yet.

The renderer may refresh at display frame rate, while player programs run only for generation jobs. A static world has no continuous player simulation loop.

## Isolation and reproducibility

Player scripts receive a capability-limited SDK, not filesystem, process, network, desktop-shell, database, or renderer access. Execution needs CPU/deadline, memory, recursion, output-size, resource, and query budgets. Script-engine interruption is one defense; a supervisor must also enforce process deadlines and operating-system restrictions. The scaffold is not a completed security sandbox.

Seeds, resource hashes, source revision, SDK/runtime versions, and snapshot revisions form generation inputs. Arbitrary system time and unpinned remote imports are excluded. Cross-platform floating-point results must not be assumed bit-identical; the world node's accepted artifact is authoritative for its committed revision.

## Decentralized operation

The node is independently deployable so communities can maintain worlds or regions. The design must distinguish identity, authorship, region authority, artifact verification, and state agreement. A signature identifies a publisher; it does not by itself establish the right to change a region.

This foundation does not choose a blockchain, consensus algorithm, cryptocurrency, or permissionless replication model. Federated authority and cross-node conflict handling require a separate protocol decision before multiple nodes can jointly commit the same world state.

## Implementation sequence

1. Generate a static house and tree and render them with a shared visual style.
2. Rebuild one local creation after a source edit; preserve successful output on error.
3. Generate a tree around a house using public geometry queries.
4. Publish revisions through one node and show the same accepted artifacts on two clients.
5. Regenerate follow-enabled creations when their dependencies change.

The primary acceptance scenario is a second author wrapping a tree around a first author's house without changing the house's source or generated artifact.
