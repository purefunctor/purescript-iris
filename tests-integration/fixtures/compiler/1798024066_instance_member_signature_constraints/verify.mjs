import { strictEqual } from "node:assert/strict";
import { added, omitted, reordered } from "./output/Main/index.js";

strictEqual(added, 42);
strictEqual(reordered, 42);
strictEqual(omitted, 7);
