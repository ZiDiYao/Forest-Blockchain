# Creation format

The creation format separates authored source, generated artifacts, and placement in a world. It is an engine-independent contract, not a serialization of a Bevy scene. The records below describe the target format; initial scaffold types may represent only a subset.

## Source package

A source package contains an entry module, immutable code and asset references, supported SDK/runtime versions, declared parameters, and package metadata. Module dependencies are resolved to pinned versions before execution. A package is not allowed to import arbitrary network URLs while generating a creation.

TypeScript is compiled to JavaScript before running in the executor. A compiled script must retain enough source mapping information to report errors against authored source.

An authored revision identifies the package and inputs that the author published. Authors may reuse or fork packages according to their licenses; forks receive their own identity and ownership.

## Generated artifact

An artifact contains:

- Scene nodes with stable IDs scoped to the creation.
- Node hierarchy and local transforms.
- Mesh buffers: positions, indices, and supported optional normals, UVs, and colors.
- References to supported materials, textures, and other immutable resources.
- Bounds and query geometry used for world inspection.
- Exact generation inputs and recorded dependencies.
- Diagnostics and execution statistics where appropriate.

Rendering geometry and query geometry may use different levels of detail. Both must describe the accepted artifact consistently enough for the world's placement and query rules.

Every node belongs to its enclosing creation. Ownership is assigned from the authenticated job/commit context, not trusted from an author-supplied owner field or node name. A node ID cannot escape its namespace and replace another creation.

## World instance

A world instance records its stable object ID, owner, source revision, parameters, seed, transform, accepted artifact, revision, and dependency update policy. Several instances may use the same package while producing different results.

The public snapshot exposes approved geometry and metadata for a defined world revision. It never gives a script a mutable engine object or another author's source-editing authority.

Pinned instances retain their referenced dependency versions. Follow-enabled instances permit regeneration under the author's chosen update policy. Rebuilding output does not rewrite source or imply that the publisher of a dependency owns the dependent creation.

## Coordinates and references

The provisional SDK types use meters, right-handed coordinates with Y up, quaternions in `[x, y, z, w]` order, and counter-clockwise front-face triangle winding. These conventions are an initial authoring contract, not a stable wire-format guarantee. Angle units for future rotation helpers, transform composition order, and texture-coordinate details must be specified before interoperable community packages are published. Conversion to renderer-specific conventions belongs at the renderer boundary. Conventions are versioned, not inferred from the active engine.

Object references use stable world IDs; artifact references include a revision or content hash. Part references additionally use a stable node ID. If a referenced object or part disappears, the runtime returns an explicit missing-reference result. A creation must decide how to handle it; silent attachment to an unrelated part is forbidden.

## Validation and limits

Before accepting an artifact, validate:

1. Schema and supported format version.
2. Finite positions, transforms, bounds, and material values.
3. Index ranges, attribute lengths, valid hierarchy, and unique scoped IDs.
4. Limits on geometry, instances, resources, texture sizes, and total output bytes.
5. Resource availability, type, integrity, and access rights.
6. Ownership and world placement rules.
7. Dependency versions and cycle constraints.

Reject an invalid replacement atomically and retain the previous accepted artifact. Validation limits need explicit error messages that point to the responsible part or resource.

## Caching and compatibility

Cache keys incorporate source/package revision, parameters, seed, relevant world inputs, compiler/SDK/runtime versions, and generation format version. A runtime or format change must not silently reinterpret an old artifact.

The committed artifact is the shared visual result. Clients may preview or independently verify it, but locally different recomputation must not silently replace a committed world revision. Migration and re-generation of old packages are explicit operations.
