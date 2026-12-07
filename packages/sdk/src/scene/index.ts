import type { TriangleMeshData } from "../geometry/index.js";
import type { MaterialDescriptor } from "../material/index.js";
import type { Transform } from "../math/index.js";
import type { WorldDependency } from "../world/index.js";

/** A part ID is stable within one creation, not a world ownership claim. */
export interface ScenePart {
  readonly id: string;
  readonly transform: Transform;
  readonly geometry: TriangleMeshData;
  readonly material: MaterialDescriptor;
}

/** Ownership and publication metadata are added and verified by the host. */
export interface CreationOutput {
  readonly parts: readonly ScenePart[];
  /** Recorded by the host; author-supplied entries never grant authority. */
  readonly dependencies: readonly WorldDependency[];
}
