import { strictEqual } from "node:assert/strict";
import { advance, advanceInt, stepInt } from "./output/Main/index.js";

strictEqual(advanceInt, advance(stepInt));
const fromSeven = advanceInt(7);
strictEqual(fromSeven(0), 7);
strictEqual(fromSeven(100000), 300007);
