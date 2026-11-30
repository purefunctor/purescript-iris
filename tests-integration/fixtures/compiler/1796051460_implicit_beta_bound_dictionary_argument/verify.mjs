import { strictEqual } from "node:assert/strict";
import { showInt } from "./output/Data.Show/index.js";
import { open, superclass } from "./output/Main/index.js";

const ordNumber = { Eq0: () => ({ eq: (left) => (right) => left === right }) };

strictEqual(open(showInt)(7), "[7][7]");
strictEqual(superclass(ordNumber)(3)(3), true);
strictEqual(superclass(ordNumber)(3)(4), false);
