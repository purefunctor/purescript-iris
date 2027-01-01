import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

let visits = 0;
const result = Main.search(i => { visits++; return i + 7; })(100000);
strictEqual(result, 100007);
strictEqual(visits, 100001);

const calls = [];
const add = Main.section(i => { calls.push(i); return 2 * i; });
deepStrictEqual(calls, [3]);
strictEqual(add(1), 7);
strictEqual(add(4), 10);
deepStrictEqual(calls, [3]);
throws(() => Main.section(() => { throw new Error("left operand"); }), /left operand/);

const compare = Main.compareFrom(i => { calls.push(i); return i; });
deepStrictEqual(calls, [3, 5]);
strictEqual(compare(4), true);
strictEqual(compare(6), false);
strictEqual(compare(NaN), true);
deepStrictEqual(calls, [3, 5]);

strictEqual(Main.offset(1), -2147483648);
strictEqual(Main.above(NaN), true);
strictEqual(Main.above(1), false);
strictEqual(Main.different(1), false);
strictEqual(Main.different(NaN), true);
