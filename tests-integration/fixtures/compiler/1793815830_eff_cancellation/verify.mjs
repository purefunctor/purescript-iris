import { deepStrictEqual } from "node:assert/strict";
import {
  run,
  runServiceCanceler,
  runThrowingObserver,
  runSelfKill,
  runFinallyDoubleKill,
} from "./output/Main/index.js";

const reports = [];
run((message) => () => reports.push(message))();
await new Promise((resolve) => setTimeout(resolve, 100));
deepStrictEqual(reports, [
  "forked",
  "canceler",
  "killed",
  "sleeping cancelled",
  "finished succeeded",
  "done",
]);

const collect = (entryPoint) => {
  const events = [];
  entryPoint((message) => () => events.push(message))();
  return events;
};

deepStrictEqual(collect(runServiceCanceler), [
  "Succeeded",
  "killing",
  "cancel",
  "Cancelled",
  "Succeeded",
]);

const observer = new Promise((resolve) => process.once("uncaughtException", resolve));
deepStrictEqual(collect(runThrowingObserver), ["cancel", "Succeeded"]);
deepStrictEqual((await observer).message, "observer");

deepStrictEqual(collect(runSelfKill), ["registered", "cancel", "Cancelled", "Succeeded"]);

deepStrictEqual(collect(runFinallyDoubleKill), [
  "cancel",
  "resuming",
  "Cancelled",
  "Succeeded",
  "Succeeded",
]);
