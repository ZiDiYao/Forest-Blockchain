/** Reference to an immutable resource; resolution is owned by the host. */
export interface AssetReference {
  readonly digest: string;
}

/** The host supplies the shader and final lighting. */
export interface MaterialDescriptor {
  readonly color: string;
  readonly texture?: AssetReference;
  readonly roughness?: number;
}
