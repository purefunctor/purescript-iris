import { deepStrictEqual } from "node:assert/strict";
import { run } from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
await new Promise((resolve) => setTimeout(resolve, 200));
deepStrictEqual(reports, [
  "acquired",
  "released",
  "during acquire cancelled",
  "acquired",
  "cancel use",
  "released",
  "during use cancelled",
  "cancel use",
  "with failing release cancelled",
]);
