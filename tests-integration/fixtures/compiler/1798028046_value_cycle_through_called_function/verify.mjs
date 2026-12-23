import assert from "node:assert/strict";

await assert.rejects(import("./output/Main/index.js"), ReferenceError);
