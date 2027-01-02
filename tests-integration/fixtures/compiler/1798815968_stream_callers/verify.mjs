import { strictEqual } from "node:assert/strict";
import { after, before, destructured } from "./output/Main/index.js";

strictEqual(before(100000), 100001);
strictEqual(after(100000), 100001);
strictEqual(destructured(100000), 99998);
