import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const expected = [2, 5, 20, 13, 27, 64];
for (let stop = 0; stop <= expected.length; stop++) {
  const seen = [];
  const run = Main.sequence(n => {
    seen.push(n);
    if (seen.length === stop) throw new Error("stop");
    return n * 2;
  })([2, 12]);
  deepStrictEqual(seen, []);
  if (stop) throws(run, /stop/);
  else run();
  deepStrictEqual(seen, expected.slice(0, stop || expected.length));
}

const made = [];
const seen = [];
const run = Main.capture(false)(n => {
  made.push(n);
  return [n];
})(value => seen.push(value))(() => seen.push("end"));
deepStrictEqual(made, [2]);
deepStrictEqual(seen, []);
run();
run();
deepStrictEqual(made, [2]);
deepStrictEqual(seen, [[2], "end", [2], "end"]);
strictEqual(seen[0], seen[2]);
