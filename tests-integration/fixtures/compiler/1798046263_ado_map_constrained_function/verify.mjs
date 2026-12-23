import { deepStrictEqual } from "node:assert/strict";
import { applied } from "./output/Main/index.js";

const { _1 } = applied;

deepStrictEqual(_1, [1, 10]);
