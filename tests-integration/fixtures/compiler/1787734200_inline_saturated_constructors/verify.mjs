import { deepStrictEqual, notStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

deepStrictEqual(Main.duringInitialization, { tag: "Local", _1: 10, _2: 12 });

if (Main.local.tag !== "Local" || Main.local._1 !== 1 || Main.local._2 !== "local") {
  throw new Error("expected the local constructor application to retain its representation");
}

const partial = Main.partial("partial");
if (partial.tag !== "Local" || partial._1 !== 2 || partial._2 !== "partial") {
  throw new Error("expected the partial constructor application to remain callable");
}

const calls = [];
const [first, second, third] = Main.repeated(n => { calls.push(n); return n; });
deepStrictEqual(calls, [3, 4, 3, 4, 5, 6]);
notStrictEqual(first, second);
deepStrictEqual(first, second);
deepStrictEqual(third, { tag: "Local", _1: 5, _2: 6 });

calls.length = 0;
const records = Main.records(n => { calls.push(n); return n; });
deepStrictEqual(calls, [1, 2, 1, 2, 3, 4, 5, 6, 7, 8]);
notStrictEqual(records[0], records[1]);
deepStrictEqual(records[0], { previous: 1, current: 2 });
deepStrictEqual(records[4], { previous: 8, current: 7 });

if (Main.empty !== "Empty") {
  throw new Error("expected the nullary constructor to retain its representation");
}

if (Main.external.tag !== "External" || Main.external._1 !== "external") {
  throw new Error("expected the external constructor application to retain its representation");
}
