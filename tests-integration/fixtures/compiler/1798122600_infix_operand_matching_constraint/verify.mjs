import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.application, 2);
strictEqual(Main.binding, 3);
