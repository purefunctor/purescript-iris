import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.bound, 10);
strictEqual(Main.mapped, 10);
