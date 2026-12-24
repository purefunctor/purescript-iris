import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.size, 1);
strictEqual(Main.depth, 2);
strictEqual(Main.solved, "int");
strictEqual(Main.given(Main.renderBoolean)(true), "boolean");
strictEqual(Main.inferred(Main.renderBoolean)(true), "boolean");
