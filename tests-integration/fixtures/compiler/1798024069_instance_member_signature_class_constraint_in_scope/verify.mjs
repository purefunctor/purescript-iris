import { strictEqual } from "node:assert/strict";
import { handle, handlerInt } from "./output/Main/index.js";

strictEqual(handle(handlerInt)({ missing: 9 })(7), 9);
