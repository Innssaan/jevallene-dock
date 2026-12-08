// Self-check for src/lib/lyrics.ts: node --experimental-strip-types scripts/check-lyrics.mjs
import assert from "node:assert/strict";
import { isSpotify, lineAt, parseLrc } from "../src/lib/lyrics.ts";

const lines = parseLrc("[ar:Someone]\n[00:12.50] first\n[00:05.00][01:00.00] chorus\n\nplain text\n[00:20:30] colon ms");
assert.deepEqual(lines.map((l) => l.t), [5000, 12500, 20300, 60000]);
assert.deepEqual(lines.map((l) => l.text), ["chorus", "first", "colon ms", "chorus"]);
assert.equal(lineAt(lines, 0), -1);
assert.equal(lineAt(lines, 5000), 0);
assert.equal(lineAt(lines, 12499), 0);
assert.equal(lineAt(lines, 30000), 2);
assert.equal(lineAt(lines, 999999), 3);
assert.equal(lineAt([], 1000), -1);
assert.ok(isSpotify("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify") && isSpotify("Spotify.exe") && !isSpotify("chrome.exe"));
console.log("lyrics: ok");
