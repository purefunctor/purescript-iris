import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import { computed, crashing, invoke, recursive, select, strictCycle } from "./output/Main/index.js";

throws(() => crashing(1), /discarded field/);
strictEqual(computed(2), 2);
strictEqual(recursive(4), 4);
throws(() => strictCycle(false), {
  name: "ReferenceError",
  message: "value was needed before it finished initializing",
});

for (const project of [select, invoke]) {
  const events = [];
  const source = {
    get run() {
      events.push("run");
      return n => events.push(n);
    },
    get other() {
      events.push("other");
      throw new Error("discarded read");
    },
  };
  throws(() => project(source), /discarded read/);
  deepStrictEqual(events, ["run", "other"]);
}
