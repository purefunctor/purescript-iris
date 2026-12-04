import { strictEqual } from "node:assert/strict";
import { full, partial } from "./output/Main/index.js";

strictEqual(partial, 24);
strictEqual(full, 24);
