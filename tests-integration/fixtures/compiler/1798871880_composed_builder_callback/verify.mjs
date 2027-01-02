import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const point = Object.freeze({ x: 2, y: 7 });
const transform = Main.transform(n => n + 1)(n => n * 2);
deepStrictEqual(transform(point), { x: 767, y: 7 });
