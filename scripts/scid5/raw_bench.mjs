// External, unchanged pinned scid-ts readIndex. Compare only scalar fields,
// not native game reading, metadata projection or validation.
import fs from "node:fs";
import assert from "node:assert/strict";
import { pathToFileURL } from "node:url";
const [modulePath, path] = process.argv.slice(2);
const { codec5 } = await import(pathToFileURL(modulePath).href);
let start = process.hrtime.bigint();
const data = fs.readFileSync(path);
const load_ns = Number(process.hrtime.bigint() - start);
start = process.hrtime.bigint();
assert.equal(data.length % 56, 0);
const rows = codec5.readIndex(data);
assert.equal(rows.length, data.length / 56);
let a = 2166136261, b = 0x9e3779b9;
for (const e of rows) {
    const fields = [
        e.whiteId, e.blackId, e.eventId, e.siteId, e.roundId,
        e.nComments, e.nVariations, e.nNags, Number(e.chess960),
        e.date, e.eventDate, e.whiteElo, e.blackElo,
        e.whiteEloType, e.blackEloType, e.flags, e.numHalfMoves,
        e.gameOffset, e.gameLength, e.storedLineCode, e.finalMatSig,
        e.result, e.eco, ...e.homePawnData,
    ];
    assert.equal(fields.length, 32);
    for (const value of fields) {
        // Bit operations use ToUint32; offset is exactly representable.
        const high = Math.floor(value / 4294967296);
        for (const word of [value >>> 0, high >>> 0]) {
            a = Math.imul(a ^ word, 16777619) >>> 0;
            const sum = (b + word) >>> 0;
            b = (((sum << 5) | (sum >>> 27)) ^ 0x85ebca6b) >>> 0;
        }
    }
}
const scan_ns = Number(process.hrtime.bigint() - start);
const digest = a.toString(16).padStart(8,"0") + b.toString(16).padStart(8,"0");
console.log(JSON.stringify({rows:rows.length,fields:32,digest,load_ns,scan_ns}));
