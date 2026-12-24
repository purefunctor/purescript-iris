import { strictEqual } from "node:assert/strict";
import { reordered, superclass } from "./output/Main/index.js";

strictEqual(reordered, 6);
strictEqual(superclass, 5);
