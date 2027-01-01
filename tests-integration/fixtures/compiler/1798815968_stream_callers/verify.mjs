import { strictEqual, throws } from "node:assert/strict";
import { after, before, destructured } from "./output/Main/index.js";

strictEqual(before(100000), 100001);
throws(() => after(100000), RangeError);
throws(() => destructured(100000), RangeError);
