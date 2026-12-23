import { strictEqual } from "node:assert/strict";
import { result, symbolResult } from "./output/Main/index.js";

strictEqual(result, 42);
strictEqual(symbolResult, 43);
