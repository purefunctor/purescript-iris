import { strictEqual } from "node:assert/strict";
import { nested, projectedCall, simple } from "./output/Main/index.js";

strictEqual(simple(5), 5);
strictEqual(nested(7), 7);
strictEqual(projectedCall(11), "11");
