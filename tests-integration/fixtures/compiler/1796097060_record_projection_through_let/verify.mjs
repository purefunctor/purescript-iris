import { strictEqual } from "node:assert/strict";
import { captured, inlined, nested, shared } from "./output/Main/index.js";

strictEqual(inlined(3), 3);
strictEqual(shared(3), 6);
strictEqual(captured(3)(undefined), 3);
strictEqual(nested(3), 3);
