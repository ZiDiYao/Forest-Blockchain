# Player SDK design

The SDK is the player's authoring surface. It must enable unfamiliar forms and interactions while keeping execution observable, bounded, and independent of the rendering engine.

This is the intended API scope, not a claim that every operation is implemented in the foundation. Public TypeScript declarations, executable SDK helpers, and Rust host bindings must evolve together.

## Authoring model

A generation function reads explicit parameters, a stable seed, approved assets, and a read-only world snapshot, then produces a static creation. There is no initial `update`, `step`, lifetime simulation, or implicit per-frame callback.

All geometry changes come from code. Parameter declarations remain code-defined generation inputs; the product's first authoring workflow must not depend on direct manipulation of geometry in a viewport.

## Modules

| Module | Initial responsibility | Extension path |
| --- | --- | --- |
| `geometry` | Primitives, curves, tubes, extrusion, custom meshes. | Surface construction and bounded mesh operations. |
| `scene` | Stable part IDs, groups, transforms, shared geometry instances. | Reusable assemblies and explicit surface references. |
| `material` | Color, approved texture assets, common cartoon material settings. | Controlled material extensions without arbitrary GPU access. |
| `world` | Public object lookup, nearby search, ray and closest-surface queries. | Opt-in typed metadata and cooperative interfaces. |
| `math` | Vectors, matrices, interpolation, noise, keyed seeded randomness. | Community generation algorithms. |
| `debug` | Logs, points, lines, labels, diagnostics, and cost reporting. | Dependency and query inspection tools. |

Raw mesh output is the escape hatch when higher-level geometry helpers are insufficient. Trees, houses, windows, and other recognizable objects are editable examples or community packages, not mandatory platform categories.

Complex algorithms such as robust mesh booleans need their own implementation and budget validation. Listing them as an extension does not make them a launch requirement.

## Geometry-based interoperability

An author can read another creation's public surface, compute a path, and generate a vine around it. The target author does not need to implement a `climbable` interface. Query results are data or restricted query handles, never mutable scene references.

Higher-level meaning cannot be inferred automatically. Identifying a doorway, invoking an opening mechanism, or interpreting a custom quantity requires opt-in metadata or interfaces with compatible types, units, and versions. Community adapters can connect these interfaces. Naming two fields identically does not establish semantic compatibility.

## Ownership and effects

Scene construction can affect only the output namespace of the running creation. Reading an object does not grant modification rights. Cooperative effects on another creation require a separately authorized interface and are outside the first static-generation milestone.

Spatial overlap is checked by world policy after generation. A program cannot claim free placement by omitting metadata or falsely declaring itself a decorative object.

## Reproducible iteration

Keyed randomness should depend on a seed and stable part/attribute keys, so adding one branch does not randomize every other part. General wall-clock access and uncontrolled randomness are excluded from the supported SDK.

The runtime records object reads and spatial query regions. Author code should not manually maintain a second dependency list. Each generation uses one coherent snapshot; it does not read live mutable state halfway through a build.

Editor completion and type checks use the same versioned contract as the executor. SDK packages cannot silently expose operations that the matching host runtime does not implement. Compatibility fixtures should exercise real host operations rather than merely checking that declaration files compile.

## Feedback and limits

Generation errors should identify the source location and, when possible, the relevant stable part ID. Debug geometry belongs to a local overlay and is excluded from published scene artifacts unless explicitly authored as geometry.

Expose useful counters such as mesh count, triangle count, instance count, query cost, output bytes, and generation duration. Enforce budgets in the host even when a player bypasses helper functions. Failed or expired jobs retain the previous successful preview; outdated results cannot overwrite newer ones.
