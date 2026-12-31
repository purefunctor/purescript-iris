import { strictEqual, throws } from "node:assert/strict";
import { initialize, invoke } from "./output/Main/index.js";

throws(() => initialize(read => read())({ call: (x, y) => x - y }), ReferenceError);
strictEqual(initialize(() => 42)({ call: (x, y) => x - y }), 42);

strictEqual(invoke({ add: x => y => x + y })({
  call(x) {
    strictEqual(this, undefined);
    return y => x - y;
  }
}), 3);
