// Run the pinned, independent MIT scid-ts codec as an isolated test oracle.
// Raw field comparison only. Its permissive malformed-input handling, writer,
// game replay and metadata semantics are deliberately outside this gate.
import fs from "node:fs";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";

const [modulePath, indexPath, nativePath, receiptPath] = process.argv.slice(2);
const { codec5 } = await import(pathToFileURL(modulePath).href);
const data = fs.readFileSync(indexPath);
assert.equal(data.length % 56, 0);
const native = fs.readFileSync(nativePath, "utf8").trim().split("\n").map(JSON.parse);
const oracle = codec5.readIndex(data);
assert.equal(oracle.length, native.length);
const hash = createHash("sha256");
for (let i = 0; i < oracle.length; i++) {
    const e = oracle[i];
    const fields = [
        e.whiteId, e.blackId, e.eventId, e.siteId, e.roundId,
        e.nComments, e.nVariations, e.nNags, Number(e.chess960),
        e.date, e.eventDate, e.whiteElo, e.blackElo,
        e.whiteEloType, e.blackEloType, e.flags, e.numHalfMoves,
        e.gameOffset, e.gameLength, e.storedLineCode, e.finalMatSig,
        e.result, e.eco, ...e.homePawnData,
    ];
    assert.deepEqual(native[i], fields, `physical row ${i}`);
    hash.update(JSON.stringify(fields) + "\n");
}
const receipt = {
    status: "independent-raw-field-parity",
    rows: oracle.length,
    fieldsPerRow: 32,
    inputSha256: createHash("sha256").update(data).digest("hex"),
    fingerprint: hash.digest("hex"),
};
fs.writeFileSync(receiptPath, JSON.stringify(receipt, null, 2) + "\n");
console.log(receipt);
