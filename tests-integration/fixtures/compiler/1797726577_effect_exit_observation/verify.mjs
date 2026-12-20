import { deepStrictEqual } from "node:assert/strict";
import { awaitInterrupted, joinInterrupted } from "./output/Main/index.js";

for (const interrupt of [joinInterrupted, awaitInterrupted]) {
  for (const another of [false, true]) {
    const events = [];
    const capture = error => events.push(`host: ${error.message}`);
    process.on("uncaughtException", capture);
    interrupt(another)(event => () => events.push(event))();
    await new Promise(resolve => setTimeout(resolve, 0));
    process.off("uncaughtException", capture);
    deepStrictEqual(events, another
      ? ["throw", "boom", "cancelled", "done"]
      : ["throw", "cancelled", "done", "host: boom"]);
  }
}
