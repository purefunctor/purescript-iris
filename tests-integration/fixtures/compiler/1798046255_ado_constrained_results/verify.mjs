import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const fields = ({ _1, _2 }) => [_1, _2];

deepStrictEqual(fields(Main.applied), [10, [1, 2, 3]]);
