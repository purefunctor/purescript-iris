import { deepStrictEqual } from "node:assert/strict";
import { Fork, Leaf, rewrite } from "./output/Main/index.js";

const visits = [];
const increment = rewrite((tree) => {
  visits.push(tree);
  return tree.tag === "Leaf" ? Leaf(tree._1 + 1) : tree;
});
deepStrictEqual(visits, []);
const result = Fork(Leaf(3))(Leaf(8));
deepStrictEqual(increment(Fork(Leaf(2))(Leaf(7))), result);
deepStrictEqual(increment(Leaf(4)), Leaf(5));
deepStrictEqual(visits, [Leaf(2), Leaf(7), result, Leaf(4)]);
