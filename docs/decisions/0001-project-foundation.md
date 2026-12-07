# ADR 0001: Project foundation

- Status: Accepted for foundation scaffolding
- Scope: Repository layout, primary technologies, and dependency boundaries

## Context

Players create a shared cartoon world exclusively through code. A creation may inspect another player's public geometry and generate an independent response, such as a tree wrapping around a building. The initial product is desktop-only and generates static artifacts. It does not require player time simulation, combat, or a predefined catalog of interaction types.

The repository started as a single Rust binary. We need a structure that supports local iteration and independently operated world nodes without coupling the player API to the renderer.

## Decision

Use a Rust workspace with three application entry points: desktop, executor, and world node. Share engine-independent model, geometry, runtime, world, protocol, and storage libraries. Keep Bevy integration in the rendering library and desktop wiring.

Use TypeScript for player authoring, compile to JavaScript, and execute through QuickJS via `rquickjs`. Put generation execution behind a process boundary and a restricted host API. The boundary requires operating-system controls and explicit budgets before it can be considered safe for hostile code.

Use Bevy to render accepted mesh/material data. A shared cartoon material vocabulary allows arbitrary player geometry while maintaining visual coherence. Players do not receive engine objects or direct access to application APIs.

Define source packages, generated artifacts, and world instances as distinct versioned concepts. Local previews and world publication use the same generation contract but different authorization and commitment paths.

Start with acyclic dependencies and author-selected pinned or follow policies. Do not add per-frame player execution or historical simulation to the initial SDK.

## Consequences

- The same core libraries can support desktop preview and headless node validation.
- The renderer can evolve without forcing player programs to use engine APIs.
- TypeScript compilation, editor integration, sandbox hardening, binary artifact transport, and node synchronization require explicit implementation work.
- Scaffold binaries and dependency declarations must not be described as a complete editor, executor, security sandbox, or multiplayer network.
- The desktop editor toolkit will be evaluated independently; embedding a WebView is not required by this decision.
- Robust geometry operations and compatibility fixtures are more valuable initially than a broad but nonfunctional SDK.
- The repository name does not prescribe a blockchain. Consensus, economic systems, and cross-node authority need separate decisions.

## Alternatives considered

- **Tauri plus Three.js:** attractive for browser-editor integration, but not selected as the initial native rendering path. A future frontend can still consume the engine-independent artifact contract.
- **Godot:** provides substantial desktop and rendering tooling, but requires additional integration with the proposed Rust world core and custom runtime.
- **Player-authored native Rust:** offers power but adds compile latency and makes safe distribution of arbitrary native code substantially harder. It is not the initial player language.
- **Direct player access to Bevy scenes:** convenient for a prototype but exposes engine-specific state and weakens ownership and compatibility boundaries.
- **Immediate time simulation or cyclic reactive rules:** unnecessary for the static-generation milestone and would complicate reproducibility and fast iteration.

## Validation milestones

Demonstrate static rendering, local replacement after a code change, a tree reading house geometry, publication through one node, and traceable follow regeneration. Multi-node consensus and historical simulation are not acceptance criteria for the foundation.
