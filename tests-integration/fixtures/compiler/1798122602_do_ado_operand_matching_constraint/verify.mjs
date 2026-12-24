import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.bound, 1);
strictEqual(Main.mapped, 2);
