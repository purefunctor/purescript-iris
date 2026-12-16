import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { shared, separate, replica, keyed } from "./output/Main/index.js";

const exits = [];
for (const action of [shared, separate, shared, replica, keyed]) {
  Eff.run({})(action)(exit => () => exits.push(exit))();
}
deepStrictEqual(exits, [
  { tag: "Succeeded", _1: { first: 1, second: 1 } },
  { tag: "Succeeded", _1: { first: 2, second: 3 } },
  { tag: "Succeeded", _1: { first: 4, second: 4 } },
  { tag: "Succeeded", _1: { first: 5, second: 6 } },
  { tag: "Succeeded", _1: 77 },
]);
