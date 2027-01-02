import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { delayed, loop, many, ordered, reversed, shared, single } from "./output/Main/index.js";

const trace = [];
function read(n) {
  trace.push(n);
  return n + 10;
}

strictEqual(many(trace)._2, trace);
deepStrictEqual(single(read)._2, [14]);
deepStrictEqual(reversed(read)._2, [11, 12]);
deepStrictEqual(shared(read)._2, [12, 12]);
deepStrictEqual(trace, [4, 2, 1, 2]);

const send = delayed(n => String(read(n)))(n => [read(n)]);
deepStrictEqual(trace, [4, 2, 1, 2, 1]);
strictEqual(send(3)._1, "11");
deepStrictEqual(send(9)._2, [19]);
deepStrictEqual(trace, [4, 2, 1, 2, 1, 3, 9]);

trace.length = 0;
deepStrictEqual(ordered(read)._2, [12, 11]);
deepStrictEqual(trace, [2, 1]);
throws(() => ordered(n => {
  if (n === 2) throw new Error("stop");
  return read(n);
}), /stop/);
deepStrictEqual(trace, [2, 1]);
throws(() => loop(2), /next/);
