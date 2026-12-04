import { strictEqual } from "node:assert/strict";
import { discard, nested, unused, used } from "./output/Main/index.js";

strictEqual(discard, 17);
strictEqual(unused, 19);
strictEqual(used, 23);
strictEqual(nested, 29);
