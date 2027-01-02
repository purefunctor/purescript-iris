import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.sum, 3);
strictEqual(Main.inlined, 43);
