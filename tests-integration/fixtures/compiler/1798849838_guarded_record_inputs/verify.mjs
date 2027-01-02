import { strictEqual } from "node:assert/strict";
import {
  accessor, computed, discard, erased, fallback, fields, guarded, otherInput, section, whole, wildcard
} from "./output/Main/index.js";

const handler = {
  other: () => 99,
  run(n) {
    return this === handler ? n : -n;
  }
};

for (const test of [fields, whole, otherInput, guarded, section, discard, wildcard]) {
  strictEqual(test(0)(true)(handler), 1);
  strictEqual(test(7)(false)(handler), -7);
}

for (const test of [erased, accessor, fallback]) {
  strictEqual(test(0)(true)(handler), 1);
  strictEqual(test(7)(false)(handler), 7);
}

strictEqual(computed(7)(() => false)(handler), 7);
