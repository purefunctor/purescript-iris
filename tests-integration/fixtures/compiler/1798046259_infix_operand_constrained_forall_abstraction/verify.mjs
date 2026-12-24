import { deepStrictEqual } from "node:assert/strict";
import { abstracted } from "./output/Main/index.js";

deepStrictEqual(abstracted, ["int", "boolean"]);
