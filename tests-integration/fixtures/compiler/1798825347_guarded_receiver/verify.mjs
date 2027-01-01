import { strictEqual } from "node:assert/strict";
import {
  fallback, folded, later, literal, matched, nested, scrutinee, selected, substituted
} from "./output/Main/index.js";

const row = {
  run(value) {
    if (this === row) return value;
    if (this?.call === row.run) return value + 100;
    return -value;
  },
  other(value) {
    return this === undefined ? value - 200 : value + 200;
  }
};

strictEqual(literal(row), 7);
strictEqual(substituted(row), 7);
strictEqual(scrutinee(row), 7);
strictEqual(fallback(row), 7);
strictEqual(folded(row), -7);
strictEqual(selected(row), -7);
strictEqual(later(row), -193);
strictEqual(matched(row), -7);
strictEqual(nested(true)(row), 107);
