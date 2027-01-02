import { strictEqual } from "node:assert/strict";
import { choose, twice } from "./output/Main/index.js";

strictEqual(choose(true), true);
strictEqual(choose(false), false);
strictEqual(twice(-5), 2);
strictEqual(twice(7), 7);
