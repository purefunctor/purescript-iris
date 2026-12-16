import { strictEqual } from "node:assert/strict";
import { holder, local, pair, readKey } from "./output/Main/index.js";

strictEqual(pair.left, pair.right);
strictEqual(local.left, local.right);
const captured = readKey(holder)(1);
strictEqual(captured, readKey(holder)(2));
strictEqual(new Set([pair.left, local.left, captured]).size, 3);
