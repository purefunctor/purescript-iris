import { deepStrictEqual } from "node:assert/strict";
import { closed, fromTail, fromVisible } from "./output/Main/index.js";

deepStrictEqual([closed, fromTail, fromVisible], [2, 4, 5]);
