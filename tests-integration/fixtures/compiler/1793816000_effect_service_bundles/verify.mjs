import assert from "node:assert/strict";
import * as program from "./output/Main/index.js";

const bundle = {
  service0: { getService: env => env["Services.First"] },
  service1: { getService: env => env["Services.Second"] },
};
for (const read of [program.reading, program.inferred]) {
  assert.equal(read(bundle)({ "Services.First": 17, "Services.Second": 23 }), 1723);
}

assert.equal(program.readingValue, 307);
assert.equal(program.inferredValue, 1113);
assert.equal(program.rankedValue, 502);
assert.equal(program.taggedValue, "tagged");
