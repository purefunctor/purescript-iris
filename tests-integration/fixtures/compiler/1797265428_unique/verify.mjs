import { strictEqual, notStrictEqual } from "node:assert/strict";
import { keys } from "./output/Main/index.js";
import { first, fourth, third } from "./output/Keys/index.js";

strictEqual(keys.alias, first);
strictEqual(keys.exported, first);
const distinct = [keys.first, first, keys.other, third, fourth];
strictEqual(new Set(distinct).size, distinct.length);
notStrictEqual(first, undefined);
