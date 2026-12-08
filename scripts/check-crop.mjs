// Self-check for src/lib/startCrop.ts: node --experimental-strip-types scripts/check-crop.mjs
import assert from "node:assert/strict";
import { CENTRED, clampZoom, cropStyle, panned } from "../src/lib/startCrop.ts";

// 200 px wide picture in a 100 px frame: 100 px to spare, so dragging 50 px right shows 50 % more of the left.
assert.equal(panned(50, 50, 200, 100, 1), 0);
assert.equal(panned(50, -25, 200, 100, 1), 75);
assert.equal(panned(10, 80, 200, 100, 1), 0, "clamped at the picture's edge");
// Nothing beyond the frame: the axis stays put until zoomed.
assert.equal(panned(50, 40, 100, 100, 1), 50);
assert.equal(panned(50, 40, 100, 100, 2), 10);
assert.equal(clampZoom(9), 5);
assert.equal(clampZoom(0.2), 1);
assert.equal(clampZoom(1.234), 1.23);
assert.equal(cropStyle(null).objectPosition, "50% 50%");
assert.equal(cropStyle(null).transform, undefined);
assert.deepEqual(cropStyle({ x: 20, y: 70, zoom: 2 }), { objectFit: "cover", objectPosition: "20% 70%", transformOrigin: "20% 70%", transform: "scale(2)" });
assert.deepEqual(CENTRED, { x: 50, y: 50, zoom: 1 });
console.log("crop: ok");
