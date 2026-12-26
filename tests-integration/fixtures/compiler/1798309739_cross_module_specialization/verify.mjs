import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { calls } from "./output/Library/foreign.js";
import { Empty, Item, discarded, partial, same, shared } from "./output/Main/index.js";

strictEqual(discarded(false), 7);
deepStrictEqual(partial(11), [11, 11]);
throws(() => discarded(true), /negative/);
deepStrictEqual(calls, [11, -1]);
const [a, b] = shared(8);
strictEqual(a, b);
const row = { first: 4, middle: Item(3), last: "z" };
strictEqual(same(row)({ ...row, middle: Item(3) }), true);
strictEqual(same(row)({ ...row, last: "q" }), false);
strictEqual(same(row)({ ...row, middle: Item(4) }), false);
strictEqual(same(row)({ ...row, middle: Empty }), false);
const reads = [];
const tracked = new Proxy(row, { get(obj, key) { reads.push(key); return obj[key]; } });
strictEqual(same(tracked)({ ...row, first: 5 }), false);
deepStrictEqual(reads, ["middle", "last", "first"]);
