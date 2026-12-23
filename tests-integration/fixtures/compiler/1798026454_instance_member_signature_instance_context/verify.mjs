import { strictEqual } from "node:assert/strict";
import { extracted } from "./output/Main/index.js";

strictEqual(extracted, 42);
