import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.bound(1), 4);
strictEqual(Main.discarded(1), 4);
