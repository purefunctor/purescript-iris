import { deepStrictEqual } from "node:assert/strict";
import { guardThenContinue, guardThenFail, guardThenJust, run } from "./output/Main/index.js";

const execute = program => new Promise(resolve => run(program)(exit => () => resolve(exit))());
const pure = value => () => ({ tag: "Pure", _1: value });

deepStrictEqual(await execute(guardThenFail(pure(30))), { tag: "Succeeded", _1: "big" });
deepStrictEqual(await execute(guardThenJust(pure({ tag: "Just", _1: 1 }))), { tag: "Succeeded", _1: "same" });
deepStrictEqual(await execute(guardThenJust(pure("Nothing"))), { tag: "Succeeded", _1: "missing" });

deepStrictEqual(await execute(guardThenContinue(pure(30))), { tag: "Succeeded", _1: "size: big!" });
deepStrictEqual(await execute(guardThenContinue(pure(10))), { tag: "Succeeded", _1: "size: small." });
deepStrictEqual(await execute(guardThenContinue(pure(0))), { tag: "Failed", _1: "zero" });

deepStrictEqual([
  await execute(guardThenFail(pure(3))),
  await execute(guardThenJust(pure({ tag: "Just", _1: 2 }))),
], [
  { tag: "Failed", _1: "small" },
  { tag: "Succeeded", _1: "conflict" },
]);
