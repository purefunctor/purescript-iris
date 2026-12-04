import { strictEqual } from "node:assert/strict";
import { explicit, once, twice } from "./output/Main/index.js";

strictEqual(once, "1");
strictEqual(twice, "1true");
strictEqual(explicit, 3);
