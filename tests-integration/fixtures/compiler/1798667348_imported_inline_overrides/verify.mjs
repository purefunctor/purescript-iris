import { deepStrictEqual, strictEqual } from "node:assert/strict";
import { aliased, control, full, other, partial, rows, shared, step, third } from "./output/Main/index.js";

strictEqual(step(7), 16);
strictEqual(control(7), 16);
strictEqual(aliased(7), 28);
strictEqual(partial(7)("!"), "7!");
strictEqual(other(7)("!"), "16!");
strictEqual(third(7)("!"), "16!");
strictEqual(full(7)("!"), "7!");
deepStrictEqual(rows([3, 4]).map(render => render("!")), ["[3,4]!", "[1]!", "[2]!"]);

const seen = [];
strictEqual(shared(x => {
  seen.push(x);
  return x + 1;
})(false)(true), 13);
deepStrictEqual(seen, [2, 3, 12, -1]);
