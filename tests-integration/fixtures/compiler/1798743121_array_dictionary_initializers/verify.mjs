import assert from "node:assert/strict";
import { describe, same } from "./output/Main/index.js";

const rows = [{ items: [1, 2] }];
assert.equal(describe(rows), "[{ items: [1,2] }]");
assert.equal(same(rows)([{ items: [1, 2] }]), true);
assert.equal(same(rows)([{ items: [1, 3] }]), false);
