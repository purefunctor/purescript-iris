import { strictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.firstOrEmpty([]), "");
strictEqual(Main.firstOrEmpty(["a", "b"]), "a");
