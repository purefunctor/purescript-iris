import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

deepStrictEqual(Main.unconstrained, [3, 1]);
strictEqual(Main.monomorphic, "constant");
