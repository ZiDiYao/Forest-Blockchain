import type { Vec2, Vec3 } from "../math/index.js";

export interface Bounds3 {
  readonly min: Vec3;
  readonly max: Vec3;
}

/** CPU-side triangle data. Indices are grouped in triples, counterclockwise. */
export interface TriangleMeshData {
  readonly positions: readonly Vec3[];
  readonly indices: readonly number[];
  readonly normals?: readonly Vec3[];
  readonly uvs?: readonly Vec2[];
}
