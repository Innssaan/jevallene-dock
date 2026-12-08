// Start button crop maths: a focal point (x / y in % of the picture) pinned to the same % of the frame, zoomed
// around it. CSS only (object-position + transform), so animated GIF / WebP keep playing. Checked by scripts/check-crop.mjs.

import type { CSSProperties } from "react";
import type { StartCrop } from "../types/jevallene";

export const CENTRED: StartCrop = { x: 50, y: 50, zoom: 1 };

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

/** How the dock and the preview draw a cropped picture (object-fit cover, focal point pinned, zoomed around it). */
export function cropStyle(crop: StartCrop | null | undefined): CSSProperties {
  const { x, y, zoom } = crop ?? CENTRED;
  return { objectFit: "cover", objectPosition: `${x}% ${y}%`, transformOrigin: `${x}% ${y}%`, transform: zoom > 1 ? `scale(${zoom})` : undefined };
}

/**
 * Focal point after dragging by `dx` px across a frame `frame` px wide whose picture is drawn `drawn` px wide (cover)
 * at `zoom`: the picture follows the pointer; an axis with nothing beyond the frame does not move.
 */
export function panned(focal: number, dx: number, drawn: number, frame: number, zoom: number): number {
  const spare = drawn * zoom - frame;
  return spare > 0.5 ? clamp(focal - (dx / spare) * 100, 0, 100) : focal;
}

export const clampZoom = (zoom: number) => Math.round(clamp(zoom, 1, 5) * 100) / 100;
