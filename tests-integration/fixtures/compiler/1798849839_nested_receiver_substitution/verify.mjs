import { strictEqual } from "node:assert/strict";
import { operand, selected } from "./output/Main/index.js";

const handler = {
  run(n) {
    return this === handler ? n : -n;
  }
};

strictEqual(selected(handler), 7);
strictEqual(operand(handler), -7);
