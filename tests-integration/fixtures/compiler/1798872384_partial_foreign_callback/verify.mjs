import { strictEqual } from "node:assert/strict";
import { partial } from "./output/Main/index.js";

const selected = partial("x");
const callback = selected(7);
strictEqual(callback(0), true);
strictEqual(selected(2)(0), false);
strictEqual(partial("y")(7)(0), false);
strictEqual(selected(7), callback);
strictEqual(partial("x")(7), callback);
