import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.direct(7), -7);
strictEqual(Main.detached(7), 7);
strictEqual(Main.increment(7), 8);
