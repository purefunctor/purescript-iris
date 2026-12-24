import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.backticks, 10);
strictEqual(Main.operators, 10);
