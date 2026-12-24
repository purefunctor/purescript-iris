import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.solved, "int");
deepStrictEqual(Main.general, ["int", "boolean"]);
