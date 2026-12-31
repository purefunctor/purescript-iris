import { strictEqual } from "node:assert/strict";
import { aliased, control, full, other, partial, step, third } from "./output/Main/index.js";

strictEqual(step(7), 16);
strictEqual(control(7), 16);
strictEqual(aliased(7), 28);
strictEqual(partial(7)("!"), "7!");
strictEqual(other(7)("!"), "16!");
strictEqual(third(7)("!"), "16!");
strictEqual(full(7)("!"), "7!");
