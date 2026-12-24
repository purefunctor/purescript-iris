import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

deepStrictEqual(Main.infixAccess, ["int", "boolean"]);
strictEqual(Main.infixSecret, 2);
deepStrictEqual(Main.operatorBranch, ["int", "boolean"]);
deepStrictEqual(Main.doBlock, ["int", "boolean"]);
deepStrictEqual(Main.adoBlock._1, ["int", "boolean"]);
