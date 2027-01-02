import { deepStrictEqual, throws } from "node:assert/strict";
import { End, Link } from "./output/Chain/index.js";
import { rewrite } from "./output/Main/index.js";

const visits = [];
const visit = rewrite((chain) => {
  visits.push(chain);
  if (chain === End) return Link(5)(End);
  throw new Error("stop");
});
throws(() => visit(Link(2)(Link(7)(End))), /stop/);
deepStrictEqual(visits, [End, Link(7)(Link(5)(End))]);
