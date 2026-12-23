import { deepStrictEqual } from "node:assert/strict";
import { handled } from "./output/Main/index.js";

deepStrictEqual(handled, [42, 1]);
