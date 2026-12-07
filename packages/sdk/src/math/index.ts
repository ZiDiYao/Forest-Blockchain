/** Coordinates use meters, a right-handed system, and positive Y up. */
export type Vec3 = readonly [x: number, y: number, z: number];

export type Vec2 = readonly [x: number, y: number];

/** Quaternion components; identity is [0, 0, 0, 1]. */
export type Quaternion = readonly [x: number, y: number, z: number, w: number];

export interface Transform {
  readonly translation: Vec3;
  readonly rotation: Quaternion;
  readonly scale: Vec3;
}
