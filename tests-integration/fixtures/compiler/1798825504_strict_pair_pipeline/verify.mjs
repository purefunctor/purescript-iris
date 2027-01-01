import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { discard, update } from "./output/Main/index.js";

const seen = [];
const read = n => { seen.push("read"); return n + 3; };
const transform = n => { seen.push("transform"); return n * 2; };
function write(value) {
  strictEqual(this, undefined);
  seen.push("write");
  return value - 1;
}

const run = update(read)(transform)(write);
deepStrictEqual(seen, []);
strictEqual(run(4), 13);
deepStrictEqual(seen, ["read", "transform", "write"]);

seen.length = 0;
strictEqual(discard(read)(transform)(4), 11);
deepStrictEqual(seen, ["read", "transform"]);

const fail = () => { throw new Error("failed"); };
seen.length = 0;
throws(() => discard(read)(fail)(4), /failed/);
throws(() => update(fail)(transform)(write)(4), /failed/);
deepStrictEqual(seen, ["read"]);
