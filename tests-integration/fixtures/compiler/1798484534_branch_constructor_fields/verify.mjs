import { strictEqual } from "node:assert/strict";
import { Action, Call, Empty, Pair, apply, invoke, pick, run, runAction, share } from "./output/Main/index.js";

const pair = Pair(3)(7);
strictEqual(pick(false)(pair), 7);
strictEqual(pick(true)(pair), 3);
strictEqual(pick(true)(Empty), 0);

function checkReceiver(n) {
  strictEqual(this, undefined);
  return n;
}
strictEqual(apply(false)(Pair(checkReceiver)(checkReceiver)), 2);

function subtract(x) {
  strictEqual(this, undefined);
  return y => x - y;
}
strictEqual(invoke(Call(subtract)(11)(4)), 7);

function effect() {
  strictEqual(this, undefined);
  return 5;
}
strictEqual(run(2)(true)(Pair(effect)(effect))(), 5);
strictEqual(runAction(Action(effect)(3)), 8);

const captured = share(false)(pair);
pair._2 = 9;
strictEqual(captured(1), 15);
