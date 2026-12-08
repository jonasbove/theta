/**
 * The ORIGINAL's answer for every area token, one per line.
 *
 * `rust/crates/theta-server/tests/places.rs` runs this to hold the Rust port
 * (`theta-server/src/places.rs`) to the TypeScript it was ported from, over
 * the whole dataset and not only the tokens the recording carries.
 *
 * It imports `backend/src/modules/places/areas.ts` as it is; nothing is
 * recomputed here. Each line is `<token>\t<JSON.stringify(areaShape(token))>`:
 * every key of `boundaries.json`, then the tokens named on the command line
 * (the ones that must have no shape, which print `null`).
 *
 *   cd backend && node --experimental-strip-types ../rust/scripts/places/original-shapes.mts land:dk
 */
import BOUNDARIES from "../../../backend/src/modules/places/boundaries.json" with { type: "json" };
import { areaShape } from "../../../backend/src/modules/places/areas.ts";

const lines: string[] = [];
for (const token of [...Object.keys(BOUNDARIES), ...process.argv.slice(2)]) {
  lines.push(`${token}\t${JSON.stringify(areaShape(token))}\n`);
}
process.stdout.write(lines.join(""));
