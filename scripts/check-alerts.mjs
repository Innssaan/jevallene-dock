// Self-check for src/lib/alerts.ts: node --experimental-strip-types --no-warnings scripts/check-alerts.mjs
import assert from "node:assert/strict";
import { eyeStep, quakeWorthAlert } from "../src/lib/alerts.ts";

const now = Date.parse("2026-12-09T03:00:00Z");
const q = { id: "2026-12-09T02:30:00+00:00", magnitude: 5.4, depth: "10 km", region: "x", time: "", potential: "", distanceKm: 120 };
const rule = { enabled: true, minMagnitude: 5, radiusKm: 300 };
assert.equal(quakeWorthAlert(q, rule, now), true);
assert.equal(quakeWorthAlert({ ...q, magnitude: 4.9 }, rule, now), false);
assert.equal(quakeWorthAlert({ ...q, distanceKm: 301 }, rule, now), false);
assert.equal(quakeWorthAlert({ ...q, id: "2026-12-08T20:00:00+00:00" }, rule, now), false, "old quake");
assert.equal(quakeWorthAlert(q, { ...rule, enabled: false }, now), false);
assert.equal(quakeWorthAlert(null, rule, now), false);

let s = { active: 0, fire: false };
for (let i = 0; i < 19; i++) s = eyeStep(s.active, 1000, 20);
assert.deepEqual(s, { active: 19, fire: false });
assert.deepEqual(eyeStep(s.active, 1000, 20), { active: 0, fire: true });
assert.deepEqual(eyeStep(15, 6 * 60_000, 20), { active: 0, fire: false }, "away resets");
console.log("alerts: ok");
