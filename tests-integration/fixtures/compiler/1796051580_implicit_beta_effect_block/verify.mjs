import { strictEqual } from "node:assert/strict";
import { showBoolean } from "./output/Data.Show/index.js";
import { record } from "./output/Main/index.js";

const action = record(showBoolean)(true);
strictEqual(action(), "[true]1");
strictEqual(action(), "[true]1");
