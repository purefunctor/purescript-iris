import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.direct, "named");
strictEqual(Main.inferred, "named");
