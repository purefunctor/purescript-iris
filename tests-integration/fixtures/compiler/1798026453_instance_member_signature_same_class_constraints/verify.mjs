import { deepStrictEqual } from "node:assert/strict";
import { swapped } from "./output/Main/index.js";

deepStrictEqual(swapped, [1, 2]);
