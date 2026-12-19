import { deepStrictEqual } from "node:assert/strict";
import { run } from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
deepStrictEqual(reports, [
  "tx succeeded 17",
  "result: succeeded 17",
  "tx succeeded 42",
  "result: failed commit failed",
  "tx failed body",
  "result: failed body",
  "tx failed body",
  "result: died cleanup",
  "tx died body",
  "result: died body",
  "tx cancelled",
  "result: cancelled",
]);
