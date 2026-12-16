import { deepStrictEqual } from "node:assert/strict";
import * as Eff from "./output/Iris.Effect.Eff/index.js";
import { program } from "./output/Main/index.js";

const exits = [];
for (const config of [3, 5]) {
  Eff.run({ config })(program)(exit => () => exits.push(exit))();
}
deepStrictEqual(exits, [
  { tag: "Succeeded", _1: 33 },
  { tag: "Succeeded", _1: 55 },
]);
