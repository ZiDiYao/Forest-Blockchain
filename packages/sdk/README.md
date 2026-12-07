# Forest SDK foundation

`@forest/sdk` contains provisional TypeScript data contracts for static,
code-authored creations. It does not yet contain geometry generators, a player
execution environment, or a callable `build(ctx)` API. The package is private
while its interfaces are being designed.

The public modules describe these responsibilities:

| Module | Responsibility |
| --- | --- |
| `geometry` | Engine-independent triangle mesh data and bounds |
| `scene` | Stable part IDs, transforms, and generated scene data |
| `material` | Parameters for the world's shared cartoon material model |
| `world` | Read-only object references, snapshots, and recorded dependencies |
| `math` | Vectors, rotations, and transforms |
| `debug` | Diagnostic geometry and messages |

Types are exported through the package root. They are design contracts, not a
stable network format, and are not automatically synchronized with Rust types.
Before runtime integration, serialization, units, validation, and compatibility
must be specified together in the creation-format design.

The intended runtime accepts player code and a fixed world snapshot, then emits
only that player's creation data. Bevy entities, operating-system APIs, and
mutable references to other players' creations are not part of this API. The
first version has no age, simulation tick, or persistent behavior state.

From the repository root:

```sh
npm run typecheck --workspace @forest/sdk
npm run build --workspace @forest/sdk
```

See [SDK design](../../docs/sdk-design.md) and
[creation format](../../docs/creation-format.md) for the intended next steps.
