import { strictEqual } from "node:assert/strict";
import { go } from "./output/Main/index.js";

strictEqual(go(), 1128);
