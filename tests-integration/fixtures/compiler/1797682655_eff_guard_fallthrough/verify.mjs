import { deepStrictEqual } from "node:assert/strict";
import { run } from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
deepStrictEqual(reports, [
  "succeeded big",
  "failed small",
  "succeeded same",
  "succeeded conflict",
  "succeeded missing",
  "succeeded size: big!",
  "succeeded size: small.",
  "failed zero",
]);
