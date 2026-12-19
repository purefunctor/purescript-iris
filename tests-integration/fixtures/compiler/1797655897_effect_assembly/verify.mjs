import { deepStrictEqual } from "node:assert/strict";
import { runProgram, runTestProgram } from "./output/Main/index.js";

const collect = run => {
  const events = [];
  run(message => () => { events.push(message); })();
  return events;
};

deepStrictEqual(collect(runProgram), [
  "open",
  "users primary",
  "orders primary",
  "report primary+primary",
  "close",
  "Succeeded",
]);

deepStrictEqual(collect(runTestProgram), [
  "users mock",
  "orders mock",
  "report mock+mock",
  "Succeeded",
]);
