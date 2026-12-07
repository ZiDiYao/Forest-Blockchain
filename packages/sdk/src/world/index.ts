import type { Bounds3 } from "../geometry/index.js";

export interface WorldObjectReference {
  readonly objectId: string;
  readonly revision: string;
}

/** A revision identifies the immutable data actually read during a build. */
export interface WorldDependency extends WorldObjectReference {}

export interface WorldObjectSummary extends WorldObjectReference {
  readonly bounds: Bounds3;
}

/** Summary metadata only; geometry-query methods are not implemented yet. */
export interface WorldSnapshotSummary {
  readonly revision: string;
  readonly objects: readonly WorldObjectSummary[];
}
