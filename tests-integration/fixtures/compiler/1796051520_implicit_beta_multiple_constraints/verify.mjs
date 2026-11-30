import { strictEqual } from "node:assert/strict";
import { showInt } from "./output/Data.Show/index.js";
import { closed, open } from "./output/Main/index.js";

strictEqual(closed, "1[true]");
strictEqual(open(showInt)(5), "[5]true[5]");
