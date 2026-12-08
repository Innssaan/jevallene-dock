// Self-check for src/lib/timeZone.ts: node --experimental-strip-types --no-warnings scripts/check-timezone.mjs
import assert from "node:assert/strict";
import { resolveTimeZone } from "../src/lib/timeZone.ts";

assert.equal(resolveTimeZone("Asia/Jakarta"), "Asia/Jakarta");
assert.equal(resolveTimeZone("jakarta"), "Asia/Jakarta");
assert.equal(resolveTimeZone(" New York "), "America/New_York");
assert.equal(resolveTimeZone("UTC"), "UTC");
assert.equal(resolveTimeZone("asia"), null);
assert.equal(resolveTimeZone(""), null);
console.log("timezone: ok");
