import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.infix_, 1);
strictEqual(Main.operator, 2);
strictEqual(Main.operatorBranch, 3);
strictEqual(Main.doBlock, 5);
strictEqual(Main.adoBlock, 6);
strictEqual(Main.infixUnsigned, 4);
strictEqual(Main.doUnsigned, 5);
strictEqual(Main.adoUnsigned, 6);
