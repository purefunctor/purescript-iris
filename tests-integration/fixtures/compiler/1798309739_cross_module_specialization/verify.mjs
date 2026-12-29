import { deepStrictEqual, notStrictEqual, strictEqual, throws } from "node:assert/strict";
import { Just, Nothing } from "./output/Data.Maybe/index.js";
import { Leaf, Node } from "./output/Library/index.js";
import { calls } from "./output/Library/foreign.js";
import { Empty, Item, captured, discarded, large, membership, partial, same, shared } from "./output/Main/index.js";

strictEqual(discarded(false), 7);
deepStrictEqual(partial(11), [11, 11]);
throws(() => discarded(true), /negative/);
deepStrictEqual(calls, [11, -1]);
const [a, b] = shared(8);
strictEqual(a, b);

const read = captured(8);
const first = read(1);
deepStrictEqual(first, { value: 8 });
strictEqual(read(2), first);
notStrictEqual(captured(8)(1), first);

calls.length = 0;
deepStrictEqual(large(7), [1031, 1032, 1033, 1034]);
const trace = [7, 8, 9, 10].flatMap(start => Array.from({ length: 1024 }, (_, i) => start + i));
deepStrictEqual(calls, [7, ...trace]);

const row = { first: 4, middle: Just(Item(3)), last: "z" };
const absent = { ...row, middle: Nothing };
strictEqual(same(row)({ ...row, middle: Just(Item(3)) }), true);
strictEqual(same(row)({ ...row, last: "q" }), false);
strictEqual(same(row)({ ...row, middle: Just(Item(4)) }), false);
strictEqual(same(row)({ ...row, middle: Just(Empty) }), false);
strictEqual(same(row)(absent), false);
strictEqual(same(absent)(row), false);
strictEqual(same(absent)(absent), true);
const reads = [];
const track = (name, value) => new Proxy(value, {
  get(obj, key) { reads.push(`${name}.${key}`); return obj[key]; }
});
strictEqual(same(track("a", row))(track("b", { ...row, first: 5 })), false);
deepStrictEqual(reads, ["a.middle", "b.middle", "a.last", "b.last", "a.first", "b.first"]);

const tree = Node(4)(Node(1)(Leaf)(Leaf))(Node(8)(Leaf)(Leaf));
deepStrictEqual(membership(NaN)(tree), [false, true, false, false, true, false, false, false, true, false]);

const unordered = Node(NaN)(Node(1)(Leaf)(Leaf))(Node(8)(Leaf)(Leaf));
deepStrictEqual(membership(8)(unordered), [true, false, false, false, false, false, false, false, true, false]);
