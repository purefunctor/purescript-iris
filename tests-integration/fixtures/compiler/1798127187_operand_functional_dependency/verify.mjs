import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.infix_, "converted");
strictEqual(Main.operator, "converted");
strictEqual(Main.bound, "converted");
strictEqual(Main.mapped, "converted");
strictEqual(Main.scoped(1), "converted");
