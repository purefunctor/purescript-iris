import { deepStrictEqual, notStrictEqual, strictEqual } from "node:assert/strict";
import { fresh, other } from "./output/Main/index.js";

const first = fresh();
deepStrictEqual(first, {});
notStrictEqual(first, fresh());

let reads = 0;
const source = { get n() { return ++reads; }, [Symbol()]: 3 };
const copy = other(source);
strictEqual(reads, 0);
deepStrictEqual(copy(), { n: 1 });
deepStrictEqual(copy(), { n: 2 });
