import { strictEqual, notStrictEqual } from "node:assert/strict";
import { left, right } from "./output/Main/index.js";

notStrictEqual(left.key, right.key);
strictEqual(left.other(0), right.key);
strictEqual(right.other(0), left.key);
