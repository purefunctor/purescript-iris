import { deepStrictEqual, strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.infixOperand, 1);
deepStrictEqual(Main.blockOperand, [10, 1]);
