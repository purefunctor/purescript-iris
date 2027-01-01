import { strictEqual } from "node:assert/strict";
import { array, computed, direct, erased, named, record, returned } from "./output/Main/index.js";

const row = {
  run(value) {
    return this === undefined ? -value : value;
  }
};

strictEqual(returned(row), -7);
strictEqual(computed(() => row), -7);
strictEqual(named(row), -7);
strictEqual(record(row), -7);
strictEqual(array(row), -7);
strictEqual(erased(row), 7);
strictEqual(direct(row), 7);
