import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.infixResult, 1);
strictEqual(Main.boundResult, 2);
strictEqual(Main.mappedResult, 3);
strictEqual(Main.polymorphicResult, 20);
