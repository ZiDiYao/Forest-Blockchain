# World rules

World rules define what a generated creation is allowed to contribute to a shared space. They are separate from geometry helpers and rendering style. The foundation records these boundaries; it does not yet implement a complete multiplayer authority system.

## Ownership

- A player controls their own authored packages and authorized instances.
- A public geometry query does not grant permission to change the queried object.
- Only authenticated, authorized publication can replace an accepted source revision or world instance.
- Author-supplied object IDs, owner fields, and metadata are untrusted input.
- Reusing or forking code creates a separately owned work subject to the source license.

## Spatial participation

Code ownership does not settle placement rights. A creation can obscure, intersect, or surround another creation without modifying its data.

World policies must therefore define buildable regions, overlap behavior, protected volumes, resource limits, and any clearance requirements. Validation applies to generated geometry and bounds, not only to author-declared categories. Optional semantic metadata may improve placement decisions but cannot bypass base rules.

The desired launch example is a tree surrounding a house while preserving the house artifact. Whether it may touch the wall, shade a window, cross an entrance, or extend outside its region is a policy decision. These permissions must be made explicit before public multiplayer deployment; this scaffold does not invent universal land ownership rules.

## Drafts, publication, and revisions

Local drafts affect only the author's preview. Publishing produces a new authored revision and requests an accepted world commit. A node checks authorization, execution policy, dependencies, resources, and placement before accepting the replacement atomically.

Clients subscribe to committed revisions and display accepted artifacts. A rejected job or publication keeps the previous accepted world result. Deletion is also an authorized, versioned world operation.

## Dependency updates

Each instance chooses one of two policies:

- **Pinned (`Fixed` in the provisional Rust type):** continue using specified dependency revisions until the author publishes an update.
- **Follow:** the author authorizes regeneration when relevant dependencies or spatial queries change.

A follow regeneration creates a traceable artifact with exact input revisions. It does not edit source and does not transfer ownership. The initial dependency graph must remain acyclic; a proposed edge that introduces a cycle is rejected with an actionable diagnostic.

Deletion or unavailability of a dependency produces an explicit result. A failed rebuild retains the previous artifact according to a documented stale-output policy and reports that it is stale; it must not pretend the artifact reflects the current world. Publication of a creation that requires unavailable inputs is rejected until those inputs or the source are corrected.

## Resource budgets

Nodes enforce limits for computation, memory, geometry, textures, queries, and total artifact size. Limits apply to raw mesh output as well as high-level helpers. Expensive or non-terminating programs cannot block the desktop or a region's publication loop indefinitely.

Permissions and execution budgets are enforced by trusted code. TypeScript types and client-side validation improve feedback but do not authorize publication or establish a security sandbox.

## Common visual language

The client controls lighting, exposure, tone mapping, and approved material implementations. Players control forms, colors, textures, and supported parameters. Unsupported materials are rejected or explicitly mapped according to a versioned policy; renderers must not silently interpret arbitrary player GPU programs.

## Independently operated nodes

A node may be run by a community. Its identity, accepted region authority, policy version, and supported protocol/runtime versions must be discoverable before a client publishes to it.

Signatures establish who issued a publication, not whether it is authorized or agreed by other nodes. Cross-node authority, replication, moderation, conflict resolution, and any blockchain integration remain separate design work. Until that protocol exists, the system must not claim permissionless consensus or joint multi-node commitment of a single region.
