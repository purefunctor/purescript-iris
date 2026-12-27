import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

for (const [left, right] of [[-3, 7], [7, -3], [1, 1]]) {
  strictEqual(Main.after(left)(right), left > right);
  strictEqual(Main.earlier(left)(right), Math.min(left, right));
  strictEqual(Main.afterDescending(left)(right), left < right);
}
