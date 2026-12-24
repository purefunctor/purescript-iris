import { strictEqual } from "node:assert/strict";
import { abstracted, applied } from "./output/Main/index.js";

strictEqual(applied, 1);
strictEqual(abstracted, 1);
