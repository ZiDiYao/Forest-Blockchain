import type { Vec3 } from "../math/index.js";

export type DebugPrimitive =
  | {
      readonly kind: "line";
      readonly from: Vec3;
      readonly to: Vec3;
      readonly color: string;
    }
  | {
      readonly kind: "label";
      readonly position: Vec3;
      readonly text: string;
    };

export interface Diagnostic {
  readonly severity: "info" | "warning" | "error";
  readonly message: string;
  readonly partId?: string;
}
