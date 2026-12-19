import { deepStrictEqual } from "node:assert/strict";
import {
  callbackDefects,
  finallyServiceStartupDefect,
  forkServiceStartupDefect,
  killWithThrowingCanceler,
  launchDefect,
  liftEffectDefect,
  observeLaunchedDefect,
  run,
  serviceStartupDefect,
  superviseChildDefect,
} from "./output/Main/index.js";

const reports = [];
const report = (message) => () => reports.push(message);
run(report)();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "released",
  "await: died boom",
  "sibling completed",
  "attempt: died boom",
  "cleanup over typed: died cleanup",
  "body over cleanup: died body",
  "kill with failing finalizer: died finalizer",
  "null: died null",
  "hostile: died non-error value",
  "parent continues",
]);

reports.length = 0;
const defects = [];
const capture = (error) => defects.push(error.message);
process.on("uncaughtException", capture);
launchDefect(report)();
superviseChildDefect();
observeLaunchedDefect(report)();
killWithThrowingCanceler(report)();
deepStrictEqual(defects, []);
deepStrictEqual(reports, []);

liftEffectDefect(report)();
serviceStartupDefect(report)();
forkServiceStartupDefect(report)();
finallyServiceStartupDefect(report)();
deepStrictEqual(reports, [
  "died action",
  "died startup",
  "parent succeeded",
  "child awaited died startup",
  "died body",
]);

reports.length = 0;
callbackDefects(report)();
deepStrictEqual(reports, [
  "construct: awaited succeeded 42",
  "execute: awaited succeeded 42",
]);

reports.length = 0;
await new Promise((resolve) => setTimeout(resolve, 0));
process.off("uncaughtException", capture);
deepStrictEqual(defects, ["root", "child", "canceler", "construct", "execute"]);
deepStrictEqual(reports, []);
