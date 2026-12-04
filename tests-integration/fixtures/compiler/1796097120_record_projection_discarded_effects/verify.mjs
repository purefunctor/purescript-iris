import { strictEqual, throws } from "node:assert/strict";
import { computed, crashing, recursive, strictCycle } from "./output/Main/index.js";

throws(() => crashing(1), /discarded field/);
strictEqual(computed(2), 2);
strictEqual(recursive(4), 4);
throws(() => strictCycle(false), {
  name: "ReferenceError",
  message: "value was needed before it finished initializing",
});
