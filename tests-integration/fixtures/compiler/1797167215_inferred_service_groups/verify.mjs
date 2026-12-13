import { deepStrictEqual } from "node:assert/strict";
import { run } from "./output/Main/index.js";

const exit = await new Promise(resolve => run(result => () => resolve(result))());
deepStrictEqual(exit, { tag: "Succeeded", _1: 45 });
